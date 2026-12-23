# ricemath-psychro

**Languages:** [Rust](https://github.com/ricemath/ricemath-psychro/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-psychro/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-psychro/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-psychro/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-psychro/blob/main/docs/c-api.md) | [Ada](https://github.com/ricemath/ricemath-psychro/blob/main/docs/ada.md) | [Excel](https://github.com/ricemath/ricemath-psychro/blob/main/docs/excel.md) | [R](https://github.com/ricemath/ricemath-psychro/blob/main/r/README.md) | [COBOL](https://github.com/ricemath/ricemath-psychro/blob/main/cobol/README.md) | [Perl (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#perl) | [Java (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#java) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#csharp) | [PHP (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#vb)

## In plain words

Air always holds some water. `ricemath-psychro` is a library that does the sums about air and the water in it. These sums have the name psychrometrics. You give the library a few facts, such as the air temperature and the relative humidity. It gives you other facts, such as the temperature at which water starts to drop out of the air. People who design heating and cooling systems use it, and so do people who work on weather, greenhouses and drying rooms. For example, a room is at 25 degrees Celsius with 50 % relative humidity. Water starts to drop on any surface in that room that is colder than 13.9 degrees Celsius, so you know if a cold pipe will get wet.

## Words to know

- **Dry-bulb temperature**: the air temperature that an ordinary thermometer shows.
- **Wet-bulb temperature**: the temperature that a thermometer shows when a wet cloth covers its tip. Water that dries off the cloth cools it. Dry air gives a lower wet-bulb temperature.
- **Dew point**: the temperature at which air is full of water. Below this temperature, water drops out of the air as dew or fog.
- **Relative humidity**: how much water the air holds, compared with the most it can hold at that temperature. The library gives it as a fraction: 0.5 means 50 %.
- **Humidity ratio**: the mass of water in the air, for each unit of mass of dry air. The unit is kg of water per kg of dry air.
- **Specific humidity**: the mass of water in the air, for each unit of mass of moist air (dry air and water together).
- **Vapour pressure**: the part of the air pressure that the water vapour makes.
- **Saturation**: the state of air that holds all the water it can hold. Relative humidity is then 1.
- **Enthalpy**: the heat content of the air. The library gives it for each kg of dry air.
- **Degree of saturation**: the humidity ratio of the air, divided by the humidity ratio of full air at the same temperature and pressure.
- **Station pressure**: the pressure that a barometer shows at its own height.
- **Sea-level pressure**: the station pressure, changed to what it would be at sea level. Weather reports use it.
- **Standard atmosphere**: a fixed model of air pressure and temperature at each height above sea level.
- **SI and IP units**: SI units are degrees Celsius, pascals, kilograms and metres. IP units are degrees Fahrenheit, pounds per square inch, pounds and feet. Each function exists in both unit systems.
- **Moist-air state**: all the main properties of one sample of air. The library collects them in a `MoistAir` value.
- **Error**: the answer of a function when it cannot give a result. It has a kind and the name of the bad input. No function stops the program.
- **NaN**: "not a number". It is a value that a computer gives for a sum that has no answer.
- **Bisection**: a search method. It halves an interval again and again until it finds the answer.

Each function below lists the SI form. The IP form has the same name, with units in degrees Fahrenheit, psi, pounds and feet. The four temperature-scale functions exist in one unit system each.

The scalar functions below have measured forms in `si`, `ip`, `si32` and `ip32`,
in the same unit-specific modules as their plain forms. Each `_u` form takes
one `Measured(value, std_dev)` per input; `_propagate` takes values, standard
deviations and an optional correlation matrix. These are first-order estimates.
Warnings use `near_limit`. A corner returns the larger standard deviation plus
the measured step; a jump makes the affected output unavailable with a reason.
A single unavailable output is an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).
Batch functions take plain numbers only.

## Temperature scales

### t_kelvin_from_t_celsius

**In plain words:** Changes a temperature from degrees Celsius to kelvin. Use it when a formula needs absolute temperature.

**Inputs:**

- `t_celsius`: temperature in degrees Celsius, in degC. Allowed: no limit in the code; the tests cover -100 to 200.

**Result:** Temperature in kelvin, in K.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.

**Method:** It adds 273.15 to the input.

**With an uncertainty:** `t_kelvin_from_t_celsius_u` (or `t_kelvin_from_t_celsius_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`; no finite input limits for this conversion. Corners: none. Jumps: none.

### t_celsius_from_t_kelvin

**In plain words:** Changes a temperature from kelvin to degrees Celsius. Use it to show an absolute temperature in a common scale.

**Inputs:**

- `t_kelvin`: temperature in kelvin, in K. Allowed: no limit in the code; the tests cover 173.15 to 473.15.

**Result:** Temperature in degrees Celsius, in degC.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.

**Method:** It subtracts 273.15 from the input.

**With an uncertainty:** `t_celsius_from_t_kelvin_u` (or `t_celsius_from_t_kelvin_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`; no finite input limits for this conversion. Corners: none. Jumps: none.

### t_rankine_from_t_fahrenheit

**In plain words:** Changes a temperature from degrees Fahrenheit to degrees Rankine. Use it for work in inch-pound (IP) units.

**Inputs:**

- `t_fahrenheit`: temperature in degrees Fahrenheit, in degF. Allowed: no limit in the code; the tests cover -148 to 392.

**Result:** Temperature in degrees Rankine, in degR.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- The shift gives a result that is not finite. The error kind is `out_of_range`.

**Method:** It adds 459.67 to the input.

**With an uncertainty:** `t_rankine_from_t_fahrenheit_u` (or `t_rankine_from_t_fahrenheit_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`; no finite input limits for this conversion. Corners: none. Jumps: none.

### t_fahrenheit_from_t_rankine

**In plain words:** Changes a temperature from degrees Rankine to degrees Fahrenheit. Use it to show an absolute IP temperature in a common scale.

**Inputs:**

- `t_rankine`: temperature in degrees Rankine, in degR. Allowed: no limit in the code; the tests cover 311.67 to 851.67.

**Result:** Temperature in degrees Fahrenheit, in degF.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- The shift gives a result that is not finite. The error kind is `out_of_range`.

**Method:** It subtracts 459.67 from the input.

**With an uncertainty:** `t_fahrenheit_from_t_rankine_u` (or `t_fahrenheit_from_t_rankine_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`; no finite input limits for this conversion. Corners: none. Jumps: none.


## Saturation and vapour pressure

### sat_vap_pres

**In plain words:** Tells you the most water vapour that air can hold at a given temperature, written as a pressure. Use it as the base of most humidity work.

**Inputs:**

- `t_dry_bulb`: dry-bulb temperature (the air temperature that an ordinary thermometer shows), in degC. Allowed: -100 to 200.

**Result:** Saturation vapour pressure, in Pa.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- `t_dry_bulb` is outside -100 to 200. The error kind is `out_of_range`.

**Method:** It evaluates the published saturation-pressure formulas, one for ice and one for liquid water.

**With an uncertainty:** `sat_vap_pres_u` (or `sat_vap_pres_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF) give `near_limit` with the larger +/-. Jumps: a saturation seam is unavailable if its run-time step exceeds 0.01 times the largest side standard deviation.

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

**With an uncertainty:** `vap_pres_from_rel_hum_u` (or `vap_pres_from_rel_hum_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF) give `near_limit` with the larger +/-. Jumps: a saturation seam is unavailable if its run-time step exceeds 0.01 times the largest side standard deviation.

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

**With an uncertainty:** `rel_hum_from_vap_pres_u` (or `rel_hum_from_vap_pres_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF) give `near_limit` with the larger +/-. Jumps: a saturation seam is unavailable if its run-time step exceeds 0.01 times the largest side standard deviation.

### vap_pres_from_t_dew_point

**In plain words:** Tells you how much water vapour the air holds when you know its dew point. Use it when a dew-point sensor is your source.

**Inputs:**

- `t_dew_point`: dew-point temperature (the temperature at which the air starts to drop water), in degC. Allowed: -100 to 200.

**Result:** Vapour pressure, in Pa.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- `t_dew_point` is outside -100 to 200. The error kind is `out_of_range`.

**Method:** It takes the saturation pressure at the dew point.

**With an uncertainty:** `vap_pres_from_t_dew_point_u` (or `vap_pres_from_t_dew_point_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF) give `near_limit` with the larger +/-. Jumps: a saturation seam is unavailable if its run-time step exceeds 0.01 times the largest side standard deviation.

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

**With an uncertainty:** `vap_pres_from_hum_ratio_u` (or `vap_pres_from_hum_ratio_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: none.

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

**With an uncertainty:** `vapor_pressure_deficit_u` (or `vapor_pressure_deficit_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: a saturation seam is unavailable if its run-time step exceeds 0.01 times the largest side standard deviation.


## Humidity conversions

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

**With an uncertainty:** `hum_ratio_from_vap_pres_u` (or `hum_ratio_from_vap_pres_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: none.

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

**With an uncertainty:** `hum_ratio_from_rel_hum_u` (or `hum_ratio_from_rel_hum_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: a saturation seam is unavailable if its run-time step exceeds 0.01 times the largest side standard deviation.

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

**With an uncertainty:** `rel_hum_from_hum_ratio_u` (or `rel_hum_from_hum_ratio_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: a saturation seam is unavailable if its run-time step exceeds 0.01 times the largest side standard deviation.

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

**With an uncertainty:** `hum_ratio_from_t_dew_point_u` (or `hum_ratio_from_t_dew_point_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: a saturation seam is unavailable if its run-time step exceeds 0.01 times the largest side standard deviation.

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

**With an uncertainty:** `hum_ratio_from_t_wet_bulb_u` (or `hum_ratio_from_t_wet_bulb_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: the wet-bulb equation at freezing (0 degC / 32 degF), including the band where two wet bulbs fit; affected outputs are unavailable with a reason, while other bundle fields stay available.

### specific_hum_from_hum_ratio

**In plain words:** Changes a humidity ratio into a specific humidity. The first counts water per kg of dry air. The second counts water per kg of moist air.

**Inputs:**

- `hum_ratio`: humidity ratio (kg of water per kg of dry air), in kg/kg. Allowed: 0 or more.

**Result:** Specific humidity, in kg/kg.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- `hum_ratio` is negative. The error kind is `out_of_range`.

**Method:** It divides the humidity ratio by one plus the humidity ratio.

**With an uncertainty:** `specific_hum_from_hum_ratio_u` (or `specific_hum_from_hum_ratio_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: none.

### hum_ratio_from_specific_hum

**In plain words:** Changes a specific humidity into a humidity ratio. Use it when your data counts water per kg of moist air.

**Inputs:**

- `specific_hum`: specific humidity (kg of water per kg of moist air), in kg/kg. Allowed: 0 or more and below 1.

**Result:** Humidity ratio, in kg/kg.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- `specific_hum` is below 0, or is 1 or above. The error kind is `out_of_range`.

**Method:** It divides the specific humidity by one minus the specific humidity.

**With an uncertainty:** `hum_ratio_from_specific_hum_u` (or `hum_ratio_from_specific_hum_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: none.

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

**With an uncertainty:** `sat_hum_ratio_u` (or `sat_hum_ratio_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: a saturation seam is unavailable if its run-time step exceeds 0.01 times the largest side standard deviation.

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

**With an uncertainty:** `degree_of_saturation_u` (or `degree_of_saturation_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: a saturation seam is unavailable if its run-time step exceeds 0.01 times the largest side standard deviation.


## Dew point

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

**With an uncertainty:** `t_dew_point_from_rel_hum_u` (or `t_dew_point_from_rel_hum_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), dew point limited to dry bulb give `near_limit` with the larger +/-. Jumps: a saturation seam is unavailable if its run-time step exceeds 0.01 times the largest side standard deviation.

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

**With an uncertainty:** `t_dew_point_from_vap_pres_u` (or `t_dew_point_from_vap_pres_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), dew point limited to dry bulb give `near_limit` with the larger +/-. Jumps: a saturation seam is unavailable if its run-time step exceeds 0.01 times the largest side standard deviation.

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

**With an uncertainty:** `t_dew_point_from_hum_ratio_u` (or `t_dew_point_from_hum_ratio_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), the humidity-ratio floor at 1e-7, dew point limited to dry bulb give `near_limit` with the larger +/-. Jumps: a saturation seam is unavailable if its run-time step exceeds 0.01 times the largest side standard deviation.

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

**With an uncertainty:** `t_dew_point_from_t_wet_bulb_u` (or `t_dew_point_from_t_wet_bulb_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), the humidity-ratio floor at 1e-7, dew point limited to dry bulb give `near_limit` with the larger +/-. Jumps: the wet-bulb equation at freezing (0 degC / 32 degF), including the band where two wet bulbs fit; affected outputs are unavailable with a reason, while other bundle fields stay available.


## Wet bulb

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

**With an uncertainty:** `t_wet_bulb_from_rel_hum_u` (or `t_wet_bulb_from_rel_hum_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: the wet-bulb equation at freezing (0 degC / 32 degF), including the band where two wet bulbs fit; affected outputs are unavailable with a reason, while other bundle fields stay available.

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

**With an uncertainty:** `t_wet_bulb_from_hum_ratio_u` (or `t_wet_bulb_from_hum_ratio_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: the wet-bulb equation at freezing (0 degC / 32 degF), including the band where two wet bulbs fit; affected outputs are unavailable with a reason, while other bundle fields stay available.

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

**With an uncertainty:** `t_wet_bulb_from_t_dew_point_u` (or `t_wet_bulb_from_t_dew_point_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: the wet-bulb equation at freezing (0 degC / 32 degF), including the band where two wet bulbs fit; affected outputs are unavailable with a reason, while other bundle fields stay available.


## Relative humidity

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

**With an uncertainty:** `rel_hum_from_t_dew_point_u` (or `rel_hum_from_t_dew_point_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF) give `near_limit` with the larger +/-. Jumps: a saturation seam is unavailable if its run-time step exceeds 0.01 times the largest side standard deviation.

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

**With an uncertainty:** `rel_hum_from_t_wet_bulb_u` (or `rel_hum_from_t_wet_bulb_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: the wet-bulb equation at freezing (0 degC / 32 degF), including the band where two wet bulbs fit; affected outputs are unavailable with a reason, while other bundle fields stay available.


## Moist-air properties

### dry_air_enthalpy

**In plain words:** Tells you the heat content of 1 kg of dry air at a temperature. Use it to size heating or cooling.

**Inputs:**

- `t_dry_bulb`: dry-bulb temperature (the air temperature that an ordinary thermometer shows), in degC. Allowed: no limit in the code; the tests cover -100 to 200.

**Result:** Enthalpy of dry air, in J/kg.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- The result overflows. The error kind is `out_of_range`.

**Method:** It multiplies the specific heat of dry air by the temperature.

**With an uncertainty:** `dry_air_enthalpy_u` (or `dry_air_enthalpy_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: none. Jumps: none.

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

**With an uncertainty:** `dry_air_volume_u` (or `dry_air_volume_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: none. Jumps: none.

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

**With an uncertainty:** `dry_air_density_u` (or `dry_air_density_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: none. Jumps: none.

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

**With an uncertainty:** `moist_air_enthalpy_u` (or `moist_air_enthalpy_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: none.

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

**With an uncertainty:** `t_dry_bulb_from_enthalpy_and_hum_ratio_u` (or `t_dry_bulb_from_enthalpy_and_hum_ratio_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: none.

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

**With an uncertainty:** `hum_ratio_from_enthalpy_and_t_dry_bulb_u` (or `hum_ratio_from_enthalpy_and_t_dry_bulb_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: none.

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

**With an uncertainty:** `moist_air_volume_u` (or `moist_air_volume_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: none.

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

**With an uncertainty:** `t_dry_bulb_from_moist_air_volume_and_hum_ratio_u` (or `t_dry_bulb_from_moist_air_volume_and_hum_ratio_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: none.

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

**With an uncertainty:** `moist_air_density_u` (or `moist_air_density_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: none.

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

**With an uncertainty:** `sat_air_enthalpy_u` (or `sat_air_enthalpy_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: a saturation seam is unavailable if its run-time step exceeds 0.01 times the largest side standard deviation.


## Atmosphere and station pressure

### standard_atm_pressure

**In plain words:** Tells you the air pressure of a standard atmosphere at a height above sea level. Use it when you have no barometer reading.

**Inputs:**

- `altitude`: height above sea level, in m. Allowed: no limit in the code; the tests cover -500 to 10000.

**Result:** Pressure of the standard atmosphere, in Pa.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- `altitude` is so high that the base of the formula is negative, or the result overflows. The error kind is `out_of_range`.

**Method:** It applies the published standard-atmosphere formula for pressure.

**With an uncertainty:** `standard_atm_pressure_u` (or `standard_atm_pressure_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: none. Jumps: none.

### standard_atm_temperature

**In plain words:** Tells you the air temperature of a standard atmosphere at a height above sea level. Use it as a default when you have no measured temperature.

**Inputs:**

- `altitude`: height above sea level, in m. Allowed: no limit in the code; the tests cover -500 to 10000.

**Result:** Temperature of the standard atmosphere, in degC.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.

**Method:** It applies the published standard-atmosphere formula for temperature.

**With an uncertainty:** `standard_atm_temperature_u` (or `standard_atm_temperature_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: none. Jumps: none.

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

**With an uncertainty:** `station_pressure_u` (or `station_pressure_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: none. Jumps: none.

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

**With an uncertainty:** `sea_level_pressure_u` (or `sea_level_pressure_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: none. Jumps: none.


## Complete states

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

**With an uncertainty:** `calc_from_rel_hum_u` (or `calc_from_rel_hum_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), the humidity-ratio floor at 1e-7, dew point limited to dry bulb give `near_limit` with the larger +/-. Jumps: the wet-bulb equation at freezing (0 degC / 32 degF), including the band where two wet bulbs fit; affected outputs are unavailable with a reason, while other bundle fields stay available.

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

**With an uncertainty:** `calc_from_t_dew_point_u` (or `calc_from_t_dew_point_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), the humidity-ratio floor at 1e-7, dew point limited to dry bulb give `near_limit` with the larger +/-. Jumps: the wet-bulb equation at freezing (0 degC / 32 degF), including the band where two wet bulbs fit; affected outputs are unavailable with a reason, while other bundle fields stay available.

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

**With an uncertainty:** `calc_from_t_wet_bulb_u` (or `calc_from_t_wet_bulb_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), the humidity-ratio floor at 1e-7, dew point limited to dry bulb give `near_limit` with the larger +/-. Jumps: the wet-bulb equation at freezing (0 degC / 32 degF), including the band where two wet bulbs fit; affected outputs are unavailable with a reason, while other bundle fields stay available.

