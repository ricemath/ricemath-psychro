# ricemath-psychro

**Languages:** [Rust](https://github.com/ricemath/ricemath-psychro/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-psychro/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-psychro/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-psychro/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-psychro/blob/main/docs/c-api.md) | [Ada](https://github.com/ricemath/ricemath-psychro/blob/main/docs/ada.md) | [Excel](https://github.com/ricemath/ricemath-psychro/blob/main/docs/excel.md) | [R](https://github.com/ricemath/ricemath-psychro/blob/main/r/README.md) | [COBOL](https://github.com/ricemath/ricemath-psychro/blob/main/cobol/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-psychro/blob/main/csharp/README.md) | [Perl](https://github.com/ricemath/ricemath-psychro/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-psychro/blob/main/java/README.md) | [Fortran](https://github.com/ricemath/ricemath-psychro/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-psychro/blob/main/docs/matlab.md) | [Kotlin](https://github.com/ricemath/ricemath-psychro/blob/main/kotlin/README.md) | [PHP](https://github.com/ricemath/ricemath-psychro/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-psychro/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-psychro/blob/main/vb/README.md)

## In plain words

Air always holds some water, and `ricemath-psychro` does the sums about it. These sums are called [psychrometrics](https://en.wikipedia.org/wiki/Psychrometrics): you give a few facts about the air, and the library gives you the others.

**What you can do with it:**

- Find the [dew point](https://en.wikipedia.org/wiki/Dew_point), the temperature at which water starts to drop out of the air: [t_dew_point_from_rel_hum](#t_dew_point_from_rel_hum).
- Turn a humidity reading into another form, such as a pressure or a mass of water: [vap_pres_from_rel_hum](#vap_pres_from_rel_hum), [hum_ratio_from_rel_hum](#hum_ratio_from_rel_hum).
- Turn a [wet-bulb](https://en.wikipedia.org/wiki/Wet-bulb_temperature) and dry-bulb reading into a [relative humidity](https://en.wikipedia.org/wiki/Relative_humidity): [rel_hum_from_t_wet_bulb](#rel_hum_from_t_wet_bulb).
- Find the heat content ([enthalpy](https://en.wikipedia.org/wiki/Enthalpy)), volume or density of moist air: [moist_air_enthalpy](#moist_air_enthalpy), [moist_air_volume](#moist_air_volume), [moist_air_density](#moist_air_density).
- Get the whole state of one air sample in one call: [calc_from_rel_hum](#calc_from_rel_hum).
- Change a pressure reading between a station and sea level: [sea_level_pressure](#sea_level_pressure), [station_pressure](#station_pressure).
- Get the pressure of a <abbr title="A fixed model of air pressure and temperature at each height above sea level">standard atmosphere</abbr> at a given height: [standard_atm_pressure](#standard_atm_pressure).

**Who uses it:**

- Engineers who design heating and cooling systems (an <abbr title="Heating, ventilation and air conditioning">HVAC</abbr> job). They check whether a cold pipe or duct will get wet.
- Weather and climate workers. They compare pressure readings from places at different heights.
- Greenhouse and farm staff. They keep the [vapour-pressure deficit](https://en.wikipedia.org/wiki/Vapour-pressure_deficit) ([vapor_pressure_deficit](#vapor_pressure_deficit)) of the air in the right range for plants.
- People who run drying rooms, dehumidifiers or storage rooms. They size the equipment from the heat and the water in the air.

**Main topics:**

- [Relative humidity](https://en.wikipedia.org/wiki/Relative_humidity): how full the air is, as a fraction of the most water it can hold at that temperature.
- [Dew point](https://en.wikipedia.org/wiki/Dew_point): the temperature at which the air is full of water and starts to drop it.
- [Wet-bulb temperature](https://en.wikipedia.org/wiki/Wet-bulb_temperature): what a thermometer shows when a wet cloth covers its tip.
- [Humidity ratio](https://en.wikipedia.org/wiki/Mixing_ratio): the mass of water for each unit of mass of dry air.
- [Vapour pressure](https://en.wikipedia.org/wiki/Vapor_pressure): the part of the air pressure that the water vapour makes.
- [Enthalpy](https://en.wikipedia.org/wiki/Enthalpy): the heat content of the air.
- [Ideal gas law](https://en.wikipedia.org/wiki/Ideal_gas_law): the link between pressure, temperature and volume that gives the volume and density of air.
- [Standard atmosphere](https://en.wikipedia.org/wiki/International_Standard_Atmosphere) and the [hypsometric equation](https://en.wikipedia.org/wiki/Hypsometric_equation): how pressure changes with height.
- [Bisection method](https://en.wikipedia.org/wiki/Bisection_method): the search that finds a dew point or a wet bulb when no direct formula exists.

**A small example.** A room is at 25 degC with a relative humidity of 0.5, at 101325 Pa. `calc_from_rel_hum(25.0, 0.5, 101325.0)` gives a humidity ratio of 0.009881 kg/kg, a wet bulb of 17.89 degC and a dew point of 13.86 degC. Water starts to drop on any surface in that room that is colder than 13.9 degC, so you know if a cold pipe will get wet.

![Saturation vapour pressure against temperature, with the room of the example marked: 25 degC, 50 % relative humidity, dew point 13.9 degC](../images/sat-vap-pres-curve.svg)

The curve is the saturation vapour pressure from [sat_vap_pres](#sat_vap_pres). The air of the example holds half of the pressure that it could hold at 25 degC. Cool the air at that pressure, and it reaches the curve at 13.9 degC. That is the dew point.

## Words to know

- **[Dry-bulb temperature](https://en.wikipedia.org/wiki/Dry-bulb_temperature)**: the air temperature that an ordinary thermometer shows.
- **[Wet-bulb temperature](https://en.wikipedia.org/wiki/Wet-bulb_temperature)**: the temperature that a thermometer shows when a wet cloth covers its tip. Water that dries off the cloth cools it. Dry air gives a lower wet-bulb temperature.
- **[Dew point](https://en.wikipedia.org/wiki/Dew_point)**: the temperature at which air is full of water. Below this temperature, water drops out of the air as dew or fog.
- **[Relative humidity](https://en.wikipedia.org/wiki/Relative_humidity)**: how much water the air holds, compared with the most it can hold at that temperature. The library gives it as a fraction: 0.5 means 50 %.
- **[Humidity ratio](https://en.wikipedia.org/wiki/Mixing_ratio)** (also called the mixing ratio): the mass of water in the air, for each unit of mass of dry air. The unit is kg of water per kg of dry air.
- **[Specific humidity](https://en.wikipedia.org/wiki/Specific_humidity)**: the mass of water in the air, for each unit of mass of moist air (dry air and water together).
- **[Vapour pressure](https://en.wikipedia.org/wiki/Vapor_pressure)**: the part of the air pressure that the water vapour makes. Physicists call this the [partial pressure](https://en.wikipedia.org/wiki/Partial_pressure) of the vapour.
- **Saturation**: the state of air that holds all the water it can hold. Relative humidity is then 1. The [saturation vapour pressure](https://en.wikipedia.org/wiki/Vapor_pressure) is the vapour pressure of air in that state.
- **[Enthalpy](https://en.wikipedia.org/wiki/Enthalpy)**: the heat content of the air. The library gives it for each kg of dry air.
- **Degree of saturation**: the humidity ratio of the air, divided by the humidity ratio of full air at the same temperature and pressure.
- **Station pressure**: the pressure that a barometer shows at its own height.
- **[Sea-level pressure](https://en.wikipedia.org/wiki/Atmospheric_pressure#Mean_sea-level_pressure)**: the station pressure, changed to what it would be at sea level. Weather reports use it.
- **[Standard atmosphere](https://en.wikipedia.org/wiki/International_Standard_Atmosphere)**: a fixed model of air pressure and temperature at each height above sea level.
- **SI and IP units**: [SI units](https://en.wikipedia.org/wiki/International_System_of_Units) are degrees Celsius, pascals, kilograms and metres. IP units are the inch-pound units: degrees Fahrenheit, <abbr title="pounds of force per square inch, a unit of pressure">psi</abbr>, pounds and feet. Each function exists in both unit systems.
- **Moist-air state**: all the main properties of one sample of air. The library collects them in a `MoistAir` value.
- **Error**: the answer of a function when it cannot give a result. It has a kind and the name of the bad input. No function stops the program.
- **[NaN](https://en.wikipedia.org/wiki/NaN)**: "not a number". It is a value that a computer gives for a sum that has no answer.
- **[Bisection](https://en.wikipedia.org/wiki/Bisection_method)**: a search method. It halves an interval again and again until it finds the answer.
- **[Ideal gas law](https://en.wikipedia.org/wiki/Ideal_gas_law)**: the rule that links the pressure, the volume and the temperature of a gas. The library uses it for the volume and the density of air.
- **[Kelvin](https://en.wikipedia.org/wiki/Kelvin) and [Rankine](https://en.wikipedia.org/wiki/Rankine_scale)**: absolute temperature scales. Zero is the lowest possible temperature. Kelvin uses the size of the Celsius degree. Rankine uses the size of the Fahrenheit degree.
- **[Triple point](https://en.wikipedia.org/wiki/Triple_point)**: the one temperature and pressure at which ice, liquid water and vapour exist together. The library switches from the ice equation to the water equation at 0.01 degC (32.018 degF).
- **[Vapour-pressure deficit](https://en.wikipedia.org/wiki/Vapour-pressure_deficit)**: the gap between the saturation vapour pressure and the actual vapour pressure of the air.

Each function below lists the SI form. The IP form has the same name, with units in degrees Fahrenheit, psi, pounds and feet. The four temperature-scale functions exist in one unit system each.

The scalar functions below have measured forms in `si`, `ip`, `si32` and `ip32`,
in the same unit-specific modules as their plain forms. Each `_u` form takes
one `Measured(value, std_dev)` per input; `_propagate` takes values, standard
deviations and an optional correlation matrix. These are first-order estimates.
Warnings use `near_limit`. A corner returns the larger standard deviation plus
the measured step; a jump makes the affected output unavailable with a reason.
A single unavailable output is an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).
Perl has the measured forms in the module `Math::RiceMath::Psychro::Uncertain`. The name of each form is the C name without the prefix, with the suffix `_u`. Each input is a number or `[value, std_dev]`. Correlated inputs go in `{ corr => [...] }`.
MATLAB and Octave have the measured forms as `ricemath.psychro.<name>_u` and `ricemath.psychro.<name>_f32_u`, in the same way as Perl. Each input is a value and a standard deviation. The result is a struct with `value`, `std_dev` and `note` for each output. The `_propagate` form for correlated inputs is not in MATLAB or Octave.
Batch functions take plain numbers only. For `moist_air_enthalpy`,
`t_dry_bulb_from_enthalpy_and_hum_ratio`, `moist_air_volume`, `moist_air_density`,
`dry_air_density` and `hum_ratio_from_vap_pres`, Rust also offers a `_values`
form. These functions use the same inputs, units and error rules as the scalar
functions below. They write f64 values and a separate i32 status array:
0 for success, NaN and an error code for a failed lane. Other lanes stay correct.
C offers `_batch` and `_f32_batch` forms for SI and IP. Python uses these columns
through `call_batch` and `call32_batch`.

Rust also offers a `_values_stats` form of each `_values` function. It gives a summary, counts at limits, a histogram and a summary for each group of the results in the same pass, and the result column need not be stored. The statistics describe the results of the formula, not the uncertainty of the inputs. A failed row is counted and left out. A percentile from a histogram is a range between two bin edges.

Sources: Welford, B. P. (1962), Technometrics 4(3), 419-420, doi:10.1080/00401706.1962.10490022 (update of the mean and the sum of squares); Chan, T. F., Golub, G. H. and LeVeque, R. J. (1983), The American Statistician 37(3), 242-247, doi:10.1080/00031305.1983.10483115 (merge of two parts). Locator: missing; read: none. The code is in the shared number crate (`ricemath_core::bulk`).

C offers a `_batch_stats` form of the six functions (SI and IP, binary64), for example `rm_psychro_moist_air_enthalpy_si_batch_stats`. It takes `first_row` and a pointer to an `RmBatchStats` structure; its first field is its own size, so that it can grow. NULL means no statistics. `rm_psychro_stats_init` makes an empty structure and `rm_psychro_stats_merge` joins two. A structure size that the library does not support gives status 10 and nothing is written. Python `call_array` and `call_batch` take `summary=True`, `limits=[...]`, `histogram=(low, high, bins)`, `groups=...`, `first_row=` and `values=False`, and give a `BulkStatistics` object with named fields and `merge`. The statistics are calculated in the library, never in a Python loop. The statistics describe the results of the formula, not the uncertainty of the inputs. A failed row is counted and left out. A percentile from a histogram is a range between two bin edges. In this version Python needs the C library for the statistics (the compiled module alone does not give them).

Sources (C and Python): the same as above (Welford 1962; Chan, Golub and LeVeque 1983). Locator: missing; read: none. The bindings add no method of their own.

R (`psychro_bulk`, `psychro_bulk_merge`), MATLAB and Octave (`ricemath_psychro_bulk`, `ricemath_psychro_bulk_merge`) and Fortran (`psychro_bulk_<function>_si`, `psychro_stats_init`, `psychro_stats_merge`) give the same six functions with optional statistics (SI units). They call the `_batch_stats` form of the C library, so the numbers and the status codes are those of C. A call with no option gives the columns only. C# `BulkStatistics.Bulk`, Go C-bridge `Bulk` and `BulkWithStatistics`, and Java `BulkStatistics.bulk` and `bulkWithStatistics` give the six functions in SI and IP with named statistics and native merge. See the [bulk guide](../guide/bulk-data.md#c-go-and-java). Ada, Perl, COBOL and Excel do not have them yet.

JavaScript (wasm) `psy.bulk` gives the six functions in SI and IP with optional statistics; `psy.statistics` creates a reusable object with `result`, `merge` and `close`. The Rust library calculates every statistic. See the [JavaScript bulk guide](../guide/bulk-data.md#javascript-wasm).

Sources (R, MATLAB, Fortran, C#, Go, Java and JavaScript): the same as above (Welford 1962; Chan, Golub and LeVeque 1983). Locator: missing; read: none. The bindings add no method of their own.

For example, `moist_air_enthalpy_values` with SI temperatures `[20.0, NaN]`
and humidity ratios `[0.01, 0.01]` gives the first enthalpy as `45502.00 J/kg`
(to two decimal places) and statuses `[0, 260]`. The second enthalpy is NaN.
See the [Rust example](../../README.md#batch-functions-and-simd).

## How the parts fit together

![Map of the function groups: readings go to the humidity ratio, the humidity ratio goes to the moist-air properties, and the pressure comes from the atmosphere functions](../images/how-the-parts-fit.svg)

- **Temperature scales** are stand-alone shifts between kelvin and degC, and between degR and degF. The air functions take degC (SI) or degF (IP) already.
- **Saturation and vapour pressure** start from [sat_vap_pres](#sat_vap_pres). It is the base of nearly every humidity function.
- **Humidity conversions** move between the forms of "how much water": relative humidity, vapour pressure, dew point, wet bulb, humidity ratio and specific humidity. The humidity ratio is the hub, and most other functions take it.
- **Dew point** and **wet bulb** functions search for a temperature. They call the humidity ratio functions inside.
- **Moist-air properties** need a temperature, a humidity ratio and often a pressure. They give the enthalpy, the volume and the density.
- **Atmosphere and station pressure** give the `pressure` input when you have no barometer, or when a weather report gives only sea-level pressure.
- **Complete states** run the usual chain for you. Use them when you need many results at once.

The usual order of calls:

1. Get the pressure: read it, or call [station_pressure](#station_pressure) or [standard_atm_pressure](#standard_atm_pressure).
2. Turn your sensor reading into a humidity ratio: [hum_ratio_from_rel_hum](#hum_ratio_from_rel_hum), [hum_ratio_from_t_dew_point](#hum_ratio_from_t_dew_point) or [hum_ratio_from_t_wet_bulb](#hum_ratio_from_t_wet_bulb).
3. Ask for the property that you need: [moist_air_enthalpy](#moist_air_enthalpy), [moist_air_volume](#moist_air_volume), [t_dew_point_from_hum_ratio](#t_dew_point_from_hum_ratio) and so on.

To skip these steps, call one of [calc_from_rel_hum](#calc_from_rel_hum), [calc_from_t_dew_point](#calc_from_t_dew_point) or [calc_from_t_wet_bulb](#calc_from_t_wet_bulb).

## Temperature scales

### t_kelvin_from_t_celsius

**In plain words:** Changes a temperature from degrees Celsius to kelvin. Use it when a formula needs absolute temperature.

**Inputs:**

- `t_celsius`: temperature in degrees Celsius, in degC. Allowed: no limit in the code; the tests cover -100 to 200.

**Result:** Temperature in kelvin, in K.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.

**Method:** It adds 273.15 to the input.

**More detail:** The [kelvin](https://en.wikipedia.org/wiki/Kelvin) scale starts at absolute zero. One kelvin is as large as one degree [Celsius](https://en.wikipedia.org/wiki/Celsius). The two scales differ only by a fixed shift, so K = degC + 273.15. The function adds that shift and checks that the result is finite. Gas-law formulas need an absolute temperature, and the volume and density functions of this library apply the same shift inside.

**How it fits:** Reverse it with [t_celsius_from_t_kelvin](#t_celsius_from_t_kelvin). For the inch-pound system use [t_rankine_from_t_fahrenheit](#t_rankine_from_t_fahrenheit). The air functions below take degrees Celsius, so you rarely call this function before them.

**With an uncertainty:** `t_kelvin_from_t_celsius_u` (or `t_kelvin_from_t_celsius_propagate` for correlated inputs). Limits: no finite input limits for this conversion; nominal inputs must be finite. Corners: none. Jumps: none.

**Sources:** method `docs/methods/si-ip.md#t_kelvin_from_t_celsius`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetTKelvinFromTCelsius and its docstring; read directly.

### t_celsius_from_t_kelvin

**In plain words:** Changes a temperature from kelvin to degrees Celsius. Use it to show an absolute temperature in a common scale.

**Inputs:**

- `t_kelvin`: temperature in kelvin, in K. Allowed: no limit in the code; the tests cover 173.15 to 473.15.

**Result:** Temperature in degrees Celsius, in degC.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.

**Method:** It subtracts 273.15 from the input.

**More detail:** This is the reverse of the shift between the two scales. A temperature in [kelvin](https://en.wikipedia.org/wiki/Kelvin) minus 273.15 gives degrees [Celsius](https://en.wikipedia.org/wiki/Celsius). Zero kelvin is absolute zero. It is -273.15 degC. The function does not reject a negative kelvin value; it only checks that the input and the result are finite.

**How it fits:** It undoes [t_kelvin_from_t_celsius](#t_kelvin_from_t_celsius). Use it to show a kelvin value, for example from a gas-law step, in degrees Celsius. The air functions, such as [sat_vap_pres](#sat_vap_pres), take degrees Celsius.

**With an uncertainty:** `t_celsius_from_t_kelvin_u` (or `t_celsius_from_t_kelvin_propagate` for correlated inputs). Limits: no finite input limits for this conversion; nominal inputs must be finite. Corners: none. Jumps: none.

**Sources:** method `docs/methods/si-ip.md#t_celsius_from_t_kelvin`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetTCelsiusFromTKelvin and its docstring; read directly.

### t_rankine_from_t_fahrenheit

**In plain words:** Changes a temperature from degrees Fahrenheit to degrees Rankine. Use it for work in inch-pound (IP) units.

**Inputs:**

- `t_fahrenheit`: temperature in degrees Fahrenheit, in degF. Allowed: no limit in the code; the tests cover -148 to 392.

**Result:** Temperature in degrees Rankine, in degR.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- The shift gives a result that is not finite. The error kind is `out_of_range`.

**Method:** It adds 459.67 to the input.

**More detail:** The [Rankine scale](https://en.wikipedia.org/wiki/Rankine_scale) is the absolute scale of the inch-pound system. One degree Rankine is as large as one degree [Fahrenheit](https://en.wikipedia.org/wiki/Fahrenheit). Zero degrees Rankine is absolute zero, which is -459.67 degF. So degR = degF + 459.67. The function adds that shift and fails with `out_of_range` if the sum is not finite.

**How it fits:** It is the IP counterpart of [t_kelvin_from_t_celsius](#t_kelvin_from_t_celsius). Reverse it with [t_fahrenheit_from_t_rankine](#t_fahrenheit_from_t_rankine).

**With an uncertainty:** `t_rankine_from_t_fahrenheit_u` (or `t_rankine_from_t_fahrenheit_propagate` for correlated inputs). Limits: no finite input limits for this conversion; nominal inputs must be finite. Corners: none. Jumps: none.

**Sources:** method `docs/methods/si-ip.md#t_rankine_from_t_fahrenheit`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetTRankineFromTFahrenheit and its docstring; read directly.

### t_fahrenheit_from_t_rankine

**In plain words:** Changes a temperature from degrees Rankine to degrees Fahrenheit. Use it to show an absolute IP temperature in a common scale.

**Inputs:**

- `t_rankine`: temperature in degrees Rankine, in degR. Allowed: no limit in the code; the tests cover 311.67 to 851.67.

**Result:** Temperature in degrees Fahrenheit, in degF.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- The shift gives a result that is not finite. The error kind is `out_of_range`.

**Method:** It subtracts 459.67 from the input.

**More detail:** This function takes an absolute temperature in the inch-pound system and gives the [Fahrenheit](https://en.wikipedia.org/wiki/Fahrenheit) value. It subtracts 459.67 from the [Rankine](https://en.wikipedia.org/wiki/Rankine_scale) value. Zero degrees Rankine is absolute zero. The function fails with `out_of_range` if the result is not finite.

**How it fits:** It undoes [t_rankine_from_t_fahrenheit](#t_rankine_from_t_fahrenheit). It is the IP counterpart of [t_celsius_from_t_kelvin](#t_celsius_from_t_kelvin).

**With an uncertainty:** `t_fahrenheit_from_t_rankine_u` (or `t_fahrenheit_from_t_rankine_propagate` for correlated inputs). Limits: no finite input limits for this conversion; nominal inputs must be finite. Corners: none. Jumps: none.

**Sources:** method `docs/methods/si-ip.md#t_fahrenheit_from_t_rankine`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetTFahrenheitFromTRankine and its docstring; read directly.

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

**More detail:** The saturation vapour pressure is the largest [partial pressure](https://en.wikipedia.org/wiki/Partial_pressure) that water vapour can have at one temperature. Air at that pressure is full: extra water condenses. The pressure rises fast with temperature. At 25 degC it is about 3169 Pa, and at 0 degC it is about 611 Pa. The code uses two fitted equations for the natural logarithm of the pressure. One is for ice, below the [triple point](https://en.wikipedia.org/wiki/Triple_point) at 0.01 degC. One is for liquid water, at 0.01 degC and above. The ice and water values do not meet exactly at the triple point. The function accepts -100 to 200 degC.

**How it fits:** It is the base of the humidity functions. [vap_pres_from_rel_hum](#vap_pres_from_rel_hum) multiplies it by the relative humidity. [rel_hum_from_vap_pres](#rel_hum_from_vap_pres) divides by it. [sat_hum_ratio](#sat_hum_ratio) turns it into a humidity ratio.

**With an uncertainty:** `sat_vap_pres_u` (or `sat_vap_pres_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF) give `near_limit` with the larger +/-. Jumps: a saturation seam is unavailable if its run-time step exceeds 0.01 times the largest side standard deviation.

**Sources:** method `docs/methods/si-ip.md#sat_vap_pres`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetSatVapPres and its docstring; read directly; Meyer, D. and Thevenard, D. (2019), PsychroLib: a library of psychrometric functions to calculate thermodynamic properties of air; Summary (paper/paper.md of the PsychroLib repository at the same commit); read directly; ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read. (See also: further reading only)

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

**More detail:** [Relative humidity](https://en.wikipedia.org/wiki/Relative_humidity) compares the vapour pressure of the air with the saturation pressure at the same temperature. So vapour pressure = relative humidity x saturation pressure. At 25 degC and a relative humidity of 0.5, the result is about 1585 Pa. The relative humidity must be a fraction from 0 to 1, not a percentage.

**How it fits:** It calls the saturation step of [sat_vap_pres](#sat_vap_pres). Reverse it with [rel_hum_from_vap_pres](#rel_hum_from_vap_pres). To get the dew point from the result, call [t_dew_point_from_vap_pres](#t_dew_point_from_vap_pres). To get a mass of water, call [hum_ratio_from_vap_pres](#hum_ratio_from_vap_pres).

**With an uncertainty:** `vap_pres_from_rel_hum_u` (or `vap_pres_from_rel_hum_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF) give `near_limit` with the larger +/-. Jumps: a saturation seam is unavailable if its run-time step exceeds 0.01 times the largest side standard deviation.

**Sources:** method `docs/methods/si-ip.md#vap_pres_from_rel_hum`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetVapPresFromRelHum and its docstring; read directly.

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

**More detail:** This function gives the [relative humidity](https://en.wikipedia.org/wiki/Relative_humidity) as the ratio of the vapour pressure to the saturation pressure at the dry-bulb temperature. A ratio of 1 means full air. The code does not cut the result at 1, so a vapour pressure above the saturation pressure gives a value above 1. It fails only for a negative vapour pressure, a temperature outside -100 to 200 degC, or an overflow.

**How it fits:** It is the reverse of [vap_pres_from_rel_hum](#vap_pres_from_rel_hum) and divides by [sat_vap_pres](#sat_vap_pres). If you know the humidity ratio instead of the vapour pressure, use [rel_hum_from_hum_ratio](#rel_hum_from_hum_ratio).

**With an uncertainty:** `rel_hum_from_vap_pres_u` (or `rel_hum_from_vap_pres_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF) give `near_limit` with the larger +/-. Jumps: a saturation seam is unavailable if its run-time step exceeds 0.01 times the largest side standard deviation.

**Sources:** method `docs/methods/si-ip.md#rel_hum_from_vap_pres`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetRelHumFromVapPres and its docstring; read directly.

### vap_pres_from_t_dew_point

**In plain words:** Tells you how much water vapour the air holds when you know its dew point. Use it when a dew-point sensor is your source.

**Inputs:**

- `t_dew_point`: dew-point temperature (the temperature at which the air starts to drop water), in degC. Allowed: -100 to 200.

**Result:** Vapour pressure, in Pa.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- `t_dew_point` is outside -100 to 200. The error kind is `out_of_range`.

**Method:** It takes the saturation pressure at the dew point.

**More detail:** At the [dew point](https://en.wikipedia.org/wiki/Dew_point) the air is full of water. So the vapour pressure of the air equals the saturation pressure at the dew-point temperature. The function evaluates the saturation pressure at that temperature. For a dew point of 13.864 degC it gives about 1585 Pa. That is the vapour pressure of air at 25 degC with a relative humidity of 0.5. The dew point must be in -100 to 200 degC.

**How it fits:** It reuses the formula of [sat_vap_pres](#sat_vap_pres) at the dew point. The reverse step is [t_dew_point_from_vap_pres](#t_dew_point_from_vap_pres). To get a humidity ratio at once, call [hum_ratio_from_t_dew_point](#hum_ratio_from_t_dew_point).

**With an uncertainty:** `vap_pres_from_t_dew_point_u` (or `vap_pres_from_t_dew_point_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF) give `near_limit` with the larger +/-. Jumps: a saturation seam is unavailable if its run-time step exceeds 0.01 times the largest side standard deviation.

**Sources:** method `docs/methods/si-ip.md#vap_pres_from_t_dew_point`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetVapPresFromTDewPoint and its docstring; read directly.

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

**More detail:** The [humidity ratio](https://en.wikipedia.org/wiki/Mixing_ratio) counts water by mass. The vapour pressure counts it by its share of the total pressure. The two are linked by the ratio of the [molar masses](https://en.wikipedia.org/wiki/Molar_mass) of water and dry air, 0.621945 in the code. The formula is p_w = p x W / (0.621945 + W). Here p is the total pressure and W is the humidity ratio. This follows from [Dalton's law](https://en.wikipedia.org/wiki/Dalton%27s_law) of partial pressures. A humidity ratio below 1e-7 is raised to 1e-7.

**How it fits:** It is the reverse of [hum_ratio_from_vap_pres](#hum_ratio_from_vap_pres). The result feeds [rel_hum_from_vap_pres](#rel_hum_from_vap_pres) and [t_dew_point_from_vap_pres](#t_dew_point_from_vap_pres).

**With an uncertainty:** `vap_pres_from_hum_ratio_u` (or `vap_pres_from_hum_ratio_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: none.

**Sources:** method `docs/methods/si-ip.md#vap_pres_from_hum_ratio`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetVapPresFromHumRatio and its docstring; read directly.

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

**More detail:** The [vapour-pressure deficit](https://en.wikipedia.org/wiki/Vapour-pressure_deficit) is the gap between the pressure of full air and the actual vapour pressure. It tells how much more water the air can take. Plants lose water faster when it is large. The code computes it as the saturation pressure times (1 - relative humidity), where the relative humidity comes from the humidity ratio and the total pressure. The result is in Pa.

**How it fits:** It combines [sat_vap_pres](#sat_vap_pres) and [rel_hum_from_hum_ratio](#rel_hum_from_hum_ratio). If you have a sensor of relative humidity, find the humidity ratio first with [hum_ratio_from_rel_hum](#hum_ratio_from_rel_hum).

**With an uncertainty:** `vapor_pressure_deficit_u` (or `vapor_pressure_deficit_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: a saturation seam is unavailable if its run-time step exceeds 0.01 times the largest side standard deviation.

**Sources:** method `docs/methods/si-ip.md#vapor_pressure_deficit`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetVaporPressureDeficit and its docstring; read directly; Oke, T. R. (1987), Boundary Layer Climates; missing; not read. (See also: further reading only)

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

**More detail:** The [humidity ratio](https://en.wikipedia.org/wiki/Mixing_ratio) W is the mass of water for each unit of mass of dry air. The formula is W = 0.621945 x p_w / (p - p_w). The number 0.621945 is the ratio of the [molar masses](https://en.wikipedia.org/wiki/Molar_mass) of water and dry air. Here p_w is the vapour pressure and p is the total pressure. Air cannot hold a vapour pressure at or above the total pressure, so that case fails with `inconsistent_inputs`. A result below 1e-7 is raised to 1e-7.

**How it fits:** It is the reverse of [vap_pres_from_hum_ratio](#vap_pres_from_hum_ratio). The humidity functions that start from a temperature, such as [hum_ratio_from_rel_hum](#hum_ratio_from_rel_hum) and [hum_ratio_from_t_dew_point](#hum_ratio_from_t_dew_point), call this step.

**With an uncertainty:** `hum_ratio_from_vap_pres_u` (or `hum_ratio_from_vap_pres_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: none.

**Sources:** method `docs/methods/si-ip.md#hum_ratio_from_vap_pres`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetHumRatioFromVapPres and its docstring; read directly.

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

**More detail:** This function turns a relative humidity into a humidity ratio, the mass of water for each kg of dry air. It first finds the vapour pressure as relative humidity x saturation pressure. Then it converts that pressure to a humidity ratio. Use it when a humidity sensor gives a relative humidity and a formula needs a mass ratio. For 25 degC, a relative humidity of 0.5 and 101325 Pa, the result is about 0.00988 kg/kg.

**How it fits:** It chains [vap_pres_from_rel_hum](#vap_pres_from_rel_hum) and [hum_ratio_from_vap_pres](#hum_ratio_from_vap_pres). Reverse it with [rel_hum_from_hum_ratio](#rel_hum_from_hum_ratio). The result feeds [moist_air_enthalpy](#moist_air_enthalpy), [moist_air_volume](#moist_air_volume) and [t_wet_bulb_from_hum_ratio](#t_wet_bulb_from_hum_ratio).

**With an uncertainty:** `hum_ratio_from_rel_hum_u` (or `hum_ratio_from_rel_hum_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: a saturation seam is unavailable if its run-time step exceeds 0.01 times the largest side standard deviation.

**Sources:** method `docs/methods/si-ip.md#hum_ratio_from_rel_hum`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetHumRatioFromRelHum and its docstring; read directly.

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

**More detail:** This function turns a humidity ratio back into a relative humidity. It converts the humidity ratio to a vapour pressure with the total pressure. Then it divides by the saturation pressure at the dry-bulb temperature. The result is a fraction; 1 means full air. A humidity ratio below 1e-7 is raised to 1e-7 before the sum.

**How it fits:** It is the reverse of [hum_ratio_from_rel_hum](#hum_ratio_from_rel_hum). It uses [vap_pres_from_hum_ratio](#vap_pres_from_hum_ratio) and [sat_vap_pres](#sat_vap_pres). The function [vapor_pressure_deficit](#vapor_pressure_deficit) builds on it.

**With an uncertainty:** `rel_hum_from_hum_ratio_u` (or `rel_hum_from_hum_ratio_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: a saturation seam is unavailable if its run-time step exceeds 0.01 times the largest side standard deviation.

**Sources:** method `docs/methods/si-ip.md#rel_hum_from_hum_ratio`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetRelHumFromHumRatio and its docstring; read directly.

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

**More detail:** At the [dew point](https://en.wikipedia.org/wiki/Dew_point) the air is full of water, so the vapour pressure of the air is the saturation pressure at the dew-point temperature. The function takes that pressure and converts it to a humidity ratio with the total pressure. The result does not depend on the dry-bulb temperature. It fails with `inconsistent_inputs` if the saturation pressure at the dew point is not below the total pressure.

**How it fits:** It chains [vap_pres_from_t_dew_point](#vap_pres_from_t_dew_point) and [hum_ratio_from_vap_pres](#hum_ratio_from_vap_pres). The reverse is [t_dew_point_from_hum_ratio](#t_dew_point_from_hum_ratio).

**With an uncertainty:** `hum_ratio_from_t_dew_point_u` (or `hum_ratio_from_t_dew_point_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: a saturation seam is unavailable if its run-time step exceeds 0.01 times the largest side standard deviation.

**Sources:** method `docs/methods/si-ip.md#hum_ratio_from_t_dew_point`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetHumRatioFromTDewPoint and its docstring; read directly.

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

**More detail:** A [wet-bulb thermometer](https://en.wikipedia.org/wiki/Wet-bulb_temperature) cools as water leaves its cloth. The cooling depends on how dry the air is. So the two temperatures give the humidity ratio. The code takes the humidity ratio of full air at the wet-bulb temperature. Then it applies an energy-balance equation with two sets of constants: one for a wet bulb at or above 0 degC and one for a wet bulb below 0 degC. The wet bulb must not be above the dry bulb. A result below 1e-7 is raised to 1e-7.

**How it fits:** This is the direct way from a wet bulb to a humidity ratio. The reverse needs a search: see [t_wet_bulb_from_hum_ratio](#t_wet_bulb_from_hum_ratio). It uses [sat_vap_pres](#sat_vap_pres) at the wet bulb. [calc_from_t_wet_bulb](#calc_from_t_wet_bulb) gives the full state from the same inputs.

**With an uncertainty:** `hum_ratio_from_t_wet_bulb_u` (or `hum_ratio_from_t_wet_bulb_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: the wet-bulb equation at freezing (0 degC / 32 degF), including the band where two wet bulbs fit; affected outputs are unavailable with a reason, while other bundle fields stay available.

**Sources:** method `docs/methods/si-ip.md#hum_ratio_from_t_wet_bulb`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetHumRatioFromTWetBulb and its docstring; read directly.

### specific_hum_from_hum_ratio

**In plain words:** Changes a humidity ratio into a specific humidity. The first counts water per kg of dry air. The second counts water per kg of moist air.

**Inputs:**

- `hum_ratio`: humidity ratio (kg of water per kg of dry air), in kg/kg. Allowed: 0 or more.

**Result:** Specific humidity, in kg/kg.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- `hum_ratio` is negative. The error kind is `out_of_range`.

**Method:** It divides the humidity ratio by one plus the humidity ratio.

**More detail:** The [specific humidity](https://en.wikipedia.org/wiki/Specific_humidity) q counts water per unit mass of moist air, which is dry air plus water. The humidity ratio W counts it per unit mass of dry air. The two are linked by q = W / (1 + W). The result is always below 1. A humidity ratio below 1e-7 is raised to 1e-7.

**How it fits:** It is the reverse of [hum_ratio_from_specific_hum](#hum_ratio_from_specific_hum). Most other functions of this library take the humidity ratio, so convert a specific humidity first.

**With an uncertainty:** `specific_hum_from_hum_ratio_u` (or `specific_hum_from_hum_ratio_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: none.

**Sources:** method `docs/methods/si-ip.md#specific_hum_from_hum_ratio`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetSpecificHumFromHumRatio and its docstring; read directly.

### hum_ratio_from_specific_hum

**In plain words:** Changes a specific humidity into a humidity ratio. Use it when your data counts water per kg of moist air.

**Inputs:**

- `specific_hum`: specific humidity (kg of water per kg of moist air), in kg/kg. Allowed: 0 or more and below 1.

**Result:** Humidity ratio, in kg/kg.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- `specific_hum` is below 0, or is 1 or above. The error kind is `out_of_range`.

**Method:** It divides the specific humidity by one minus the specific humidity.

**More detail:** This function converts a [specific humidity](https://en.wikipedia.org/wiki/Specific_humidity) q (water per unit mass of moist air) to a humidity ratio W (water per unit mass of dry air). The formula is W = q / (1 - q). The input must be at least 0 and below 1. A result below 1e-7 is raised to 1e-7.

**How it fits:** It is the reverse of [specific_hum_from_hum_ratio](#specific_hum_from_hum_ratio). Its result feeds functions such as [moist_air_enthalpy](#moist_air_enthalpy) and [t_wet_bulb_from_hum_ratio](#t_wet_bulb_from_hum_ratio).

**With an uncertainty:** `hum_ratio_from_specific_hum_u` (or `hum_ratio_from_specific_hum_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: none.

**Sources:** method `docs/methods/si-ip.md#hum_ratio_from_specific_hum`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetHumRatioFromSpecificHum and its docstring; read directly.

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

**More detail:** The saturation humidity ratio is the most water, by mass, that one kg of dry air can hold at a given temperature and pressure. The function takes the saturation vapour pressure and converts it to a humidity ratio with the total pressure. It fails with `inconsistent_inputs` if the saturation pressure is not below the total pressure. This happens in hot air at low pressure.

**How it fits:** It chains [sat_vap_pres](#sat_vap_pres) and [hum_ratio_from_vap_pres](#hum_ratio_from_vap_pres). [degree_of_saturation](#degree_of_saturation) divides a humidity ratio by it. [sat_air_enthalpy](#sat_air_enthalpy) uses it.

**With an uncertainty:** `sat_hum_ratio_u` (or `sat_hum_ratio_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: a saturation seam is unavailable if its run-time step exceeds 0.01 times the largest side standard deviation.

**Sources:** method `docs/methods/si-ip.md#sat_hum_ratio`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetSatHumRatio and its docstring; read directly.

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

**More detail:** The degree of saturation compares the humidity ratio of the air with the humidity ratio of full air at the same temperature and pressure. It is 0.5 for air that holds half of the water it could hold, by mass. It is close to the [relative humidity](https://en.wikipedia.org/wiki/Relative_humidity) but not equal to it, because the two use mass and pressure. The code divides the humidity ratio (raised to at least 1e-7) by the saturation humidity ratio.

**How it fits:** It divides by [sat_hum_ratio](#sat_hum_ratio). Compare it with [rel_hum_from_hum_ratio](#rel_hum_from_hum_ratio), which uses pressures. [calc_from_rel_hum](#calc_from_rel_hum) and its siblings return it in the `MoistAir` state.

**With an uncertainty:** `degree_of_saturation_u` (or `degree_of_saturation_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: a saturation seam is unavailable if its run-time step exceeds 0.01 times the largest side standard deviation.

**Sources:** method `docs/methods/si-ip.md#degree_of_saturation`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetDegreeOfSaturation and its docstring; read directly; ASHRAE (2009), ASHRAE Handbook - Fundamentals, chapter 1 (2009); missing; not read. (See also: further reading only)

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

**More detail:** The [dew point](https://en.wikipedia.org/wiki/Dew_point) is the temperature at which cooling air becomes full of water. Below it, water drops out as dew or fog. The code first finds the vapour pressure as relative humidity x saturation pressure. Then it searches for the temperature whose saturation pressure equals it, with the [bisection method](https://en.wikipedia.org/wiki/Bisection_method). For 25 degC and a relative humidity of 0.5 the result is 13.864 degC. The result is never above the dry bulb. A cold pipe below this temperature gets wet.

**How it fits:** It chains [vap_pres_from_rel_hum](#vap_pres_from_rel_hum) and [t_dew_point_from_vap_pres](#t_dew_point_from_vap_pres). The reverse is [rel_hum_from_t_dew_point](#rel_hum_from_t_dew_point). [calc_from_rel_hum](#calc_from_rel_hum) returns it with other values.

**With an uncertainty:** `t_dew_point_from_rel_hum_u` (or `t_dew_point_from_rel_hum_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), dew point limited to dry bulb give `near_limit` with the larger +/-. Jumps: a saturation seam is unavailable if its run-time step exceeds 0.01 times the largest side standard deviation.

**Sources:** method `docs/methods/si-ip.md#t_dew_point_from_rel_hum`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetTDewPointFromRelHum and its docstring; read directly.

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

**More detail:** The [dew point](https://en.wikipedia.org/wiki/Dew_point) is the temperature at which the saturation pressure equals the vapour pressure of the air. The saturation pressure rises with temperature, so only one temperature fits. The code finds it with the [bisection method](https://en.wikipedia.org/wiki/Bisection_method) between -100 and 200 degC. It stops when the bracket is narrower than 1e-14 degrees. The dry-bulb temperature must be in -100 to 200 degC as well, and the result is never above it.

**How it fits:** It is the reverse of [vap_pres_from_t_dew_point](#vap_pres_from_t_dew_point). Other dew-point functions, such as [t_dew_point_from_rel_hum](#t_dew_point_from_rel_hum) and [t_dew_point_from_hum_ratio](#t_dew_point_from_hum_ratio), end with this search.

**With an uncertainty:** `t_dew_point_from_vap_pres_u` (or `t_dew_point_from_vap_pres_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), dew point limited to dry bulb give `near_limit` with the larger +/-. Jumps: a saturation seam is unavailable if its run-time step exceeds 0.01 times the largest side standard deviation.

**Sources:** method `docs/methods/si-ip.md#t_dew_point_from_vap_pres`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetTDewPointFromVapPres and its docstring; read directly.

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

**More detail:** This function finds the [dew point](https://en.wikipedia.org/wiki/Dew_point) of air that holds a known mass of water. It first converts the humidity ratio to a vapour pressure with the total pressure. Then it searches for the temperature whose saturation pressure equals that vapour pressure, with the [bisection method](https://en.wikipedia.org/wiki/Bisection_method). The result is never above the dry bulb.

**How it fits:** It chains [vap_pres_from_hum_ratio](#vap_pres_from_hum_ratio) and [t_dew_point_from_vap_pres](#t_dew_point_from_vap_pres). The reverse is [hum_ratio_from_t_dew_point](#hum_ratio_from_t_dew_point).

**With an uncertainty:** `t_dew_point_from_hum_ratio_u` (or `t_dew_point_from_hum_ratio_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), the humidity-ratio floor at 1e-7, dew point limited to dry bulb give `near_limit` with the larger +/-. Jumps: a saturation seam is unavailable if its run-time step exceeds 0.01 times the largest side standard deviation.

**Sources:** method `docs/methods/si-ip.md#t_dew_point_from_hum_ratio`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetTDewPointFromHumRatio and its docstring; read directly.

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

**More detail:** A [wet-bulb](https://en.wikipedia.org/wiki/Wet-bulb_temperature) reading and a dry-bulb reading together fix the moisture of the air. The function finds the humidity ratio from the two temperatures. Then it finds the [dew point](https://en.wikipedia.org/wiki/Dew_point) that matches this humidity ratio. The wet bulb is never above the dry bulb, and the dew point is never above the wet bulb.

**How it fits:** It chains [hum_ratio_from_t_wet_bulb](#hum_ratio_from_t_wet_bulb) and [t_dew_point_from_hum_ratio](#t_dew_point_from_hum_ratio). The reverse is [t_wet_bulb_from_t_dew_point](#t_wet_bulb_from_t_dew_point).

**With an uncertainty:** `t_dew_point_from_t_wet_bulb_u` (or `t_dew_point_from_t_wet_bulb_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), the humidity-ratio floor at 1e-7, dew point limited to dry bulb give `near_limit` with the larger +/-. Jumps: the wet-bulb equation at freezing (0 degC / 32 degF), including the band where two wet bulbs fit; affected outputs are unavailable with a reason, while other bundle fields stay available.

**Sources:** method `docs/methods/si-ip.md#t_dew_point_from_t_wet_bulb`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetTDewPointFromTWetBulb and its docstring; read directly.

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

**More detail:** This function gives the reading of a [wet-bulb thermometer](https://en.wikipedia.org/wiki/Wet-bulb_temperature) for air with a known relative humidity. The wet-bulb equation cannot be solved for the wet bulb in closed form. So the code first converts the relative humidity to a humidity ratio. Then it searches for the wet bulb that gives that ratio, with the [bisection method](https://en.wikipedia.org/wiki/Bisection_method). The search runs between the dew point and the dry bulb.

**How it fits:** It chains [hum_ratio_from_rel_hum](#hum_ratio_from_rel_hum) and [t_wet_bulb_from_hum_ratio](#t_wet_bulb_from_hum_ratio). The reverse is [rel_hum_from_t_wet_bulb](#rel_hum_from_t_wet_bulb).

**With an uncertainty:** `t_wet_bulb_from_rel_hum_u` (or `t_wet_bulb_from_rel_hum_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: the wet-bulb equation at freezing (0 degC / 32 degF), including the band where two wet bulbs fit; affected outputs are unavailable with a reason, while other bundle fields stay available.

**Sources:** method `docs/methods/si-ip.md#t_wet_bulb_from_rel_hum`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetTWetBulbFromRelHum and its docstring; read directly.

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

**More detail:** The wet-bulb equation gives the humidity ratio for a wet bulb. This function turns it around. It first finds the dew point of the air. The wet bulb lies between the dew point and the dry bulb, and the humidity ratio of the equation rises with the wet bulb. So the code searches this interval with the [bisection method](https://en.wikipedia.org/wiki/Bisection_method). The equation uses one set of constants for a wet bulb at or above 0 degC and another set below 0 degC.

**How it fits:** It is the reverse of [hum_ratio_from_t_wet_bulb](#hum_ratio_from_t_wet_bulb). The other wet-bulb functions, [t_wet_bulb_from_rel_hum](#t_wet_bulb_from_rel_hum) and [t_wet_bulb_from_t_dew_point](#t_wet_bulb_from_t_dew_point), call it.

**With an uncertainty:** `t_wet_bulb_from_hum_ratio_u` (or `t_wet_bulb_from_hum_ratio_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: the wet-bulb equation at freezing (0 degC / 32 degF), including the band where two wet bulbs fit; affected outputs are unavailable with a reason, while other bundle fields stay available.

**Sources:** method `docs/methods/si-ip.md#t_wet_bulb_from_hum_ratio`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetTWetBulbFromHumRatio and its docstring; read directly.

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

**More detail:** This function gives the [wet-bulb](https://en.wikipedia.org/wiki/Wet-bulb_temperature) temperature of air with a known [dew point](https://en.wikipedia.org/wiki/Dew_point). It converts the dew point to a humidity ratio with the total pressure. Then it searches for the wet bulb that gives that ratio. The dew point must not be above the dry bulb. The wet bulb of the result lies between the dew point and the dry bulb.

**How it fits:** It chains [hum_ratio_from_t_dew_point](#hum_ratio_from_t_dew_point) and [t_wet_bulb_from_hum_ratio](#t_wet_bulb_from_hum_ratio). The reverse is [t_dew_point_from_t_wet_bulb](#t_dew_point_from_t_wet_bulb).

**With an uncertainty:** `t_wet_bulb_from_t_dew_point_u` (or `t_wet_bulb_from_t_dew_point_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: the wet-bulb equation at freezing (0 degC / 32 degF), including the band where two wet bulbs fit; affected outputs are unavailable with a reason, while other bundle fields stay available.

**Sources:** method `docs/methods/si-ip.md#t_wet_bulb_from_t_dew_point`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetTWetBulbFromTDewPoint and its docstring; read directly.

## Number types

Each function `name` takes `f64` numbers. The form `name_f32` takes `f32` numbers and rounds its result one time. The form `name_u` takes measured numbers, each with a standard deviation. The form `name_ratio` takes integers and exact ratios.

The `_ratio` result is exact only when the inputs are exact. It is an `f64`, so it is rounded one time when it is returned. An integer that `f64` cannot hold, such as a 64-bit integer above 2^53, is an error and is not rounded. The list in `docs/number-forms.tsv` shows which forms each function has.

```rust
use ricemath_psychro::si;

let f64_form = si::dry_air_density(25.0, 101_325.0)?; // 1.1839581498317484
let f32_form = si::dry_air_density_f32(25.0_f32, 101_325.0_f32)?; // 1.1839582
let ratio_form = si::dry_air_density_ratio(25_i64, 101_325_i64)?; // 1.1839581498317484
# Ok::<(), ricemath_psychro::Error>(())
```

```rust
use ricemath_psychro::si;
use ricemath_psychro::uncertain::Measured;

let p = si::sat_vap_pres_u(Measured::new(25.0, 0.1)?)?; // value 3169.2164701436163
# Ok::<(), ricemath_psychro::Error>(())
```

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

**More detail:** At the [dew point](https://en.wikipedia.org/wiki/Dew_point) the vapour pressure of the air equals the saturation pressure at the dew-point temperature. So the [relative humidity](https://en.wikipedia.org/wiki/Relative_humidity) is the saturation pressure at the dew point divided by the saturation pressure at the dry bulb. The dew point must not be above the dry bulb, or the call fails with `inconsistent_inputs`. This function needs no total pressure.

**How it fits:** The reverse is [t_dew_point_from_rel_hum](#t_dew_point_from_rel_hum). It uses [sat_vap_pres](#sat_vap_pres) twice. For a state from a wet bulb, use [rel_hum_from_t_wet_bulb](#rel_hum_from_t_wet_bulb).

**With an uncertainty:** `rel_hum_from_t_dew_point_u` (or `rel_hum_from_t_dew_point_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF) give `near_limit` with the larger +/-. Jumps: a saturation seam is unavailable if its run-time step exceeds 0.01 times the largest side standard deviation.

**Sources:** method `docs/methods/si-ip.md#rel_hum_from_t_dew_point`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetRelHumFromTDewPoint and its docstring; read directly.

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

**More detail:** A [wet-bulb](https://en.wikipedia.org/wiki/Wet-bulb_temperature) and a dry-bulb reading together give the [relative humidity](https://en.wikipedia.org/wiki/Relative_humidity). This pair is the classic way to measure humidity with a sling psychrometer. The code finds the humidity ratio from the two temperatures. Then it converts that ratio to a relative humidity with the total pressure.

**How it fits:** It chains [hum_ratio_from_t_wet_bulb](#hum_ratio_from_t_wet_bulb) and [rel_hum_from_hum_ratio](#rel_hum_from_hum_ratio). The reverse is [t_wet_bulb_from_rel_hum](#t_wet_bulb_from_rel_hum).

**With an uncertainty:** `rel_hum_from_t_wet_bulb_u` (or `rel_hum_from_t_wet_bulb_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: the wet-bulb equation at freezing (0 degC / 32 degF), including the band where two wet bulbs fit; affected outputs are unavailable with a reason, while other bundle fields stay available.

**Sources:** method `docs/methods/si-ip.md#rel_hum_from_t_wet_bulb`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetRelHumFromTWetBulb and its docstring; read directly.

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

**More detail:** [Enthalpy](https://en.wikipedia.org/wiki/Enthalpy) is the heat content of the air. For dry air the code takes the specific heat of dry air times the temperature. In SI that is 1.006 kJ/(kg K) x t, and the function gives it in J/kg. The enthalpy is zero for dry air at 0 degC, and it is negative below 0 degC.

**How it fits:** Add the water to get the full value with [moist_air_enthalpy](#moist_air_enthalpy). Dry air has no water, so the humidity ratio is 0.

**With an uncertainty:** `dry_air_enthalpy_u` (or `dry_air_enthalpy_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: none. Jumps: none.

**Sources:** method `docs/methods/si-ip.md#dry_air_enthalpy`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetDryAirEnthalpy and its docstring; read directly.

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

**More detail:** The specific volume is the volume that one kg of dry air fills. The code uses the [ideal gas law](https://en.wikipedia.org/wiki/Ideal_gas_law): v = R x T / p. Here R is the gas constant of dry air (287.042 J/(kg K) in SI), T is the absolute temperature and p is the pressure. The function fails if the absolute temperature is zero or below.

**How it fits:** Its inverse is [dry_air_density](#dry_air_density). For humid air use [moist_air_volume](#moist_air_volume), which adds the effect of the water.

**With an uncertainty:** `dry_air_volume_u` (or `dry_air_volume_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: none. Jumps: none.

**Sources:** method `docs/methods/si-ip.md#dry_air_volume`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetDryAirVolume and its docstring; read directly.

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

**More detail:** The density is the mass of dry air in one unit of volume. The code uses the [ideal gas law](https://en.wikipedia.org/wiki/Ideal_gas_law): density = p / (R x T). Here R is the gas constant of dry air (287.042 J/(kg K) in SI), T is the absolute temperature and p is the pressure. It is the inverse of the dry-air specific volume.

**How it fits:** It is the inverse of [dry_air_volume](#dry_air_volume). For humid air use [moist_air_density](#moist_air_density).

**With an uncertainty:** `dry_air_density_u` (or `dry_air_density_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: none. Jumps: none.

**Sources:** method `docs/methods/si-ip.md#dry_air_density`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetDryAirDensity and its docstring; read directly.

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

**More detail:** [Enthalpy](https://en.wikipedia.org/wiki/Enthalpy) is the heat content of the air. The value is for each kg of dry air. The code adds two parts. The first is the heat of the dry air, 1.006 x t. The second is the heat of the water vapour, W x (2501 + 1.86 x t). These numbers are for SI, with t in degC. The sum is in kJ/kg, and the SI function gives it in J/kg. The number 2501 is the latent-heat term for water. The enthalpy is zero for dry air at 0 degC.

**How it fits:** It builds on [dry_air_enthalpy](#dry_air_enthalpy). Solve it for temperature with [t_dry_bulb_from_enthalpy_and_hum_ratio](#t_dry_bulb_from_enthalpy_and_hum_ratio), or for the humidity ratio with [hum_ratio_from_enthalpy_and_t_dry_bulb](#hum_ratio_from_enthalpy_and_t_dry_bulb). For full air use [sat_air_enthalpy](#sat_air_enthalpy).

**With an uncertainty:** `moist_air_enthalpy_u` (or `moist_air_enthalpy_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: none.

**Sources:** method `docs/methods/si-ip.md#moist_air_enthalpy`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetMoistAirEnthalpy and its docstring; read directly.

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

**More detail:** This function turns the enthalpy equation around to find the dry-bulb temperature. The equation is h = 1.006 t + W (2501 + 1.86 t) in kJ/kg, so t = (h - 2501 W) / (1.006 + 1.86 W). The code scales the enthalpy from J/kg first. Use it to find the temperature after a heating or cooling step that changes the enthalpy but not the humidity ratio.

**How it fits:** It is the reverse of [moist_air_enthalpy](#moist_air_enthalpy) for the temperature. The sibling [hum_ratio_from_enthalpy_and_t_dry_bulb](#hum_ratio_from_enthalpy_and_t_dry_bulb) solves for the humidity ratio instead.

**With an uncertainty:** `t_dry_bulb_from_enthalpy_and_hum_ratio_u` (or `t_dry_bulb_from_enthalpy_and_hum_ratio_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: none.

**Sources:** method `docs/methods/si-ip.md#t_dry_bulb_from_enthalpy_and_hum_ratio`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetTDryBulbFromEnthalpyAndHumRatio and its docstring; read directly.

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

**More detail:** This function turns the enthalpy equation around to find the humidity ratio. The equation is h = 1.006 t + W (2501 + 1.86 t) in kJ/kg, so W = (h - 1.006 t) / (2501 + 1.86 t). The code fails with `out_of_range` if the denominator is zero or below. A result below 1e-7 is raised to 1e-7.

**How it fits:** It is the reverse of [moist_air_enthalpy](#moist_air_enthalpy) for the humidity ratio. The sibling [t_dry_bulb_from_enthalpy_and_hum_ratio](#t_dry_bulb_from_enthalpy_and_hum_ratio) solves for the temperature.

**With an uncertainty:** `hum_ratio_from_enthalpy_and_t_dry_bulb_u` (or `hum_ratio_from_enthalpy_and_t_dry_bulb_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: none.

**Sources:** method `docs/methods/si-ip.md#hum_ratio_from_enthalpy_and_t_dry_bulb`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetHumRatioFromEnthalpyAndTDryBulb and its docstring; read directly.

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

**More detail:** The specific volume is the volume that the moist air fills, for each kg of dry air. The code uses the [ideal gas law](https://en.wikipedia.org/wiki/Ideal_gas_law) with a correction for the water: v = R x T x (1 + 1.607858 W) / p. Here R is the gas constant of dry air (287.042 J/(kg K) in SI), T is the absolute temperature, W is the humidity ratio and p is the pressure. Moist air takes more volume than dry air at the same pressure and temperature.

**How it fits:** It extends [dry_air_volume](#dry_air_volume). The mass of the moist air is (1 + W), so [moist_air_density](#moist_air_density) divides by this volume. Reverse it for the temperature with [t_dry_bulb_from_moist_air_volume_and_hum_ratio](#t_dry_bulb_from_moist_air_volume_and_hum_ratio).

**With an uncertainty:** `moist_air_volume_u` (or `moist_air_volume_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: none.

**Sources:** method `docs/methods/si-ip.md#moist_air_volume`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetMoistAirVolume and its docstring; read directly.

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

**More detail:** This function turns the volume equation around. From v = R x T x (1 + 1.607858 W) / p it gets T = v x p / (R x (1 + 1.607858 W)). Then it subtracts the shift to the absolute scale to give a temperature in degC. Use it when a flow measurement gives the volume of a given mass of air.

**How it fits:** It is the reverse of [moist_air_volume](#moist_air_volume) for the temperature.

**With an uncertainty:** `t_dry_bulb_from_moist_air_volume_and_hum_ratio_u` (or `t_dry_bulb_from_moist_air_volume_and_hum_ratio_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: none.

**Sources:** method `docs/methods/si-ip.md#t_dry_bulb_from_moist_air_volume_and_hum_ratio`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetTDryBulbFromMoistAirVolumeAndHumRatio and its docstring; read directly.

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

**More detail:** The density is the mass of the moist air in one unit of volume. The mass is the dry air plus the water, which is (1 + W) kg for each kg of dry air. The code divides it by the moist-air specific volume: density = (1 + W) / v. Humid air is a little lighter than dry air at the same temperature and pressure, because water vapour is lighter than air.

**How it fits:** It builds on [moist_air_volume](#moist_air_volume). For dry air use [dry_air_density](#dry_air_density).

**With an uncertainty:** `moist_air_density_u` (or `moist_air_density_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: none.

**Sources:** method `docs/methods/si-ip.md#moist_air_density`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetMoistAirDensity and its docstring; read directly.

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

**More detail:** This function gives the [enthalpy](https://en.wikipedia.org/wiki/Enthalpy) of full air, for each kg of dry air. The code finds the saturation humidity ratio at the temperature and pressure. Then it puts that ratio in the moist-air enthalpy equation. It is a common input for the design of cooling coils.

**How it fits:** It chains [sat_hum_ratio](#sat_hum_ratio) and [moist_air_enthalpy](#moist_air_enthalpy). Compare it with the enthalpy of your air, to see how far the air is from full.

**With an uncertainty:** `sat_air_enthalpy_u` (or `sat_air_enthalpy_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), the humidity-ratio floor at 1e-7 give `near_limit` with the larger +/-. Jumps: a saturation seam is unavailable if its run-time step exceeds 0.01 times the largest side standard deviation.

**Sources:** method `docs/methods/si-ip.md#sat_air_enthalpy`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetSatAirEnthalpy and its docstring; read directly.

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

**More detail:** The [standard atmosphere](https://en.wikipedia.org/wiki/International_Standard_Atmosphere) is a fixed model of air pressure and temperature at each height. In SI the code gives the pressure as 101325 Pa x (1 - 2.25577e-5 x h)^5.2559, with the altitude h in metres. At sea level it gives 101325 Pa. The formula fails when the term in brackets is negative, which happens far above the range of the model. Use it when you have no barometer reading.

**How it fits:** Use [station_pressure](#station_pressure) instead if you know the sea-level pressure of the day. The result is the `pressure` input of most other functions. The matching temperature is [standard_atm_temperature](#standard_atm_temperature).

**With an uncertainty:** `standard_atm_pressure_u` (or `standard_atm_pressure_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: none. Jumps: none.

**Sources:** method `docs/methods/si-ip.md#standard_atm_pressure`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetStandardAtmPressure and its docstring; read directly.

### standard_atm_temperature

**In plain words:** Tells you the air temperature of a standard atmosphere at a height above sea level. Use it as a default when you have no measured temperature.

**Inputs:**

- `altitude`: height above sea level, in m. Allowed: no limit in the code; the tests cover -500 to 10000.

**Result:** Temperature of the standard atmosphere, in degC.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.

**Method:** It applies the published standard-atmosphere formula for temperature.

**More detail:** This function gives the air temperature of the [standard atmosphere](https://en.wikipedia.org/wiki/International_Standard_Atmosphere) at a height. It starts at 15 degC at sea level. It falls by 0.0065 degC for each metre of altitude (SI form). So the temperature is 15 - 0.0065 x h in degC, with h in metres. The formula is a straight line and has no range limit in the code.

**How it fits:** It pairs with [standard_atm_pressure](#standard_atm_pressure). Both describe the same model atmosphere.

**With an uncertainty:** `standard_atm_temperature_u` (or `standard_atm_temperature_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: none. Jumps: none.

**Sources:** method `docs/methods/si-ip.md#standard_atm_temperature`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetStandardAtmTemperature and its docstring; read directly.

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

**More detail:** A barometer at a high place reads a lower pressure than one at sea level. Weather reports give the sea-level value. This function reverses that reduction. It uses the [hypsometric equation](https://en.wikipedia.org/wiki/Hypsometric_equation) with the mean temperature of the air column between the station and sea level. The scale height is H = 287.055 x T / 9.807 (SI), where T is the absolute mean temperature. The result is the sea-level pressure divided by exp(h / H).

**How it fits:** It is the reverse of [sea_level_pressure](#sea_level_pressure). Use its result as the `pressure` input of the humidity functions at your site. With no reading, use [standard_atm_pressure](#standard_atm_pressure).

**With an uncertainty:** `station_pressure_u` (or `station_pressure_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: none. Jumps: none.

**Sources:** method `docs/methods/si-ip.md#station_pressure`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetStationPressure and its docstring; read directly.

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

**More detail:** Weather maps compare pressures at one level, sea level. A barometer at height h reads less pressure than at sea level. This function reduces the reading to sea level. It uses the [hypsometric equation](https://en.wikipedia.org/wiki/Hypsometric_equation) with the mean temperature of the air column. The code finds the mean as the dry-bulb temperature plus 0.0065 x h / 2. The scale height is H = 287.055 x T / 9.807 (SI), with T absolute. The result is the station pressure times exp(h / H).

**How it fits:** It is the reverse of [station_pressure](#station_pressure). Do not use its result for humidity work at the station. For that, use the station pressure itself as the `pressure` input.

**With an uncertainty:** `sea_level_pressure_u` (or `sea_level_pressure_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: none. Jumps: none.

**Sources:** method `docs/methods/si-ip.md#sea_level_pressure`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetSeaLevelPressure and its docstring; read directly; Hess (1959), Introduction to Theoretical Meteorology; missing; not read; Stull (2000), Meteorology for Scientists and Engineers; missing; not read. (See also: further reading only)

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

**More detail:** This function gives all main properties of one air sample in one call. It finds the humidity ratio first. Then it finds the wet bulb and the dew point. It ends with the vapour pressure, the enthalpy, the volume and the degree of saturation. For 25 degC, a relative humidity of 0.5 and 101325 Pa, the humidity ratio is 0.009881 kg/kg, the wet bulb is 17.89 degC and the dew point is 13.86 degC.

**How it fits:** It calls [hum_ratio_from_rel_hum](#hum_ratio_from_rel_hum), [t_wet_bulb_from_hum_ratio](#t_wet_bulb_from_hum_ratio), [t_dew_point_from_hum_ratio](#t_dew_point_from_hum_ratio), [moist_air_enthalpy](#moist_air_enthalpy), [moist_air_volume](#moist_air_volume) and [degree_of_saturation](#degree_of_saturation). The other two entry points are [calc_from_t_dew_point](#calc_from_t_dew_point) and [calc_from_t_wet_bulb](#calc_from_t_wet_bulb).

**With an uncertainty:** `calc_from_rel_hum_u` (or `calc_from_rel_hum_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), the humidity-ratio floor at 1e-7, dew point limited to dry bulb give `near_limit` with the larger +/-. Jumps: the wet-bulb equation at freezing (0 degC / 32 degF), including the band where two wet bulbs fit; affected outputs are unavailable with a reason, while other bundle fields stay available.

**Sources:** method `docs/methods/si-ip.md#calc_from_rel_hum`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function CalcPsychrometricsFromRelHum and its docstring; read directly; Meyer, D. and Thevenard, D. (2019), PsychroLib: a library of psychrometric functions to calculate thermodynamic properties of air; Summary (paper/paper.md of the PsychroLib repository at the same commit); read directly.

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

**More detail:** This function gives all main properties of one air sample when you know the dew point. It converts the dew point to a humidity ratio first. Then it finds the wet bulb and the relative humidity from that ratio. It ends with the vapour pressure, the enthalpy, the volume and the degree of saturation. The dew point must not be above the dry bulb.

**How it fits:** It calls [hum_ratio_from_t_dew_point](#hum_ratio_from_t_dew_point) and then the same steps as [calc_from_rel_hum](#calc_from_rel_hum). The third entry point is [calc_from_t_wet_bulb](#calc_from_t_wet_bulb).

**With an uncertainty:** `calc_from_t_dew_point_u` (or `calc_from_t_dew_point_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), the humidity-ratio floor at 1e-7, dew point limited to dry bulb give `near_limit` with the larger +/-. Jumps: the wet-bulb equation at freezing (0 degC / 32 degF), including the band where two wet bulbs fit; affected outputs are unavailable with a reason, while other bundle fields stay available.

**Sources:** method `docs/methods/si-ip.md#calc_from_t_dew_point`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function CalcPsychrometricsFromTDewPoint and its docstring; read directly; Meyer, D. and Thevenard, D. (2019), PsychroLib: a library of psychrometric functions to calculate thermodynamic properties of air; Summary (paper/paper.md of the PsychroLib repository at the same commit); read directly.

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

**More detail:** This function gives all main properties of one air sample when you know the wet bulb and the dry bulb. It finds the humidity ratio from the two temperatures first. Then it finds the dew point and the relative humidity from that ratio. It ends with the vapour pressure, the enthalpy, the volume and the degree of saturation. The wet bulb must not be above the dry bulb.

**How it fits:** It calls [hum_ratio_from_t_wet_bulb](#hum_ratio_from_t_wet_bulb) and then the same steps as [calc_from_rel_hum](#calc_from_rel_hum). The other entry points are [calc_from_t_dew_point](#calc_from_t_dew_point) and [calc_from_rel_hum](#calc_from_rel_hum).

**With an uncertainty:** `calc_from_t_wet_bulb_u` (or `calc_from_t_wet_bulb_propagate` for correlated inputs). Limits: nominal +/- 2 standard deviations outside the input ranges listed above gives `near_limit`. Corners: ice/water saturation at 0.01 degC (32.018 degF), the humidity-ratio floor at 1e-7, dew point limited to dry bulb give `near_limit` with the larger +/-. Jumps: the wet-bulb equation at freezing (0 degC / 32 degF), including the band where two wet bulbs fit; affected outputs are unavailable with a reason, while other bundle fields stay available.

**Sources:** method `docs/methods/si-ip.md#calc_from_t_wet_bulb`; The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence); src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function CalcPsychrometricsFromTWetBulb and its docstring; read directly; Meyer, D. and Thevenard, D. (2019), PsychroLib: a library of psychrometric functions to calculate thermodynamic properties of air; Summary (paper/paper.md of the PsychroLib repository at the same commit); read directly.

### air_state

**In Rust, C, WebAssembly and Python:** this function is in the Rust crate (module `whole_task`), the C library (`rm_psychro_air_state_si`), the WebAssembly package (`air_state`) and Python (`air_state`). The other languages do not have it yet. In C, WebAssembly and Python the second value is a plain number: a caller with measured inputs uses the uncertain forms of `calc_from_rel_hum`, `calc_from_t_dew_point` and `calc_from_t_wet_bulb`.

**In plain words:** Gives the whole state of the air in one record from two measured values and the pressure. You do not need to choose and join small functions.

**Inputs:**

- `t_dry_bulb`: dry-bulb temperature, in degC. Allowed: -100 to 200.
- `second`: one of `RelativeHumidity` (a fraction from 0 to 1: write 0.5, not 50), `DewPoint` (degC) or `WetBulb` (degC).
- `pressure`: total air pressure, in Pa (not kPa). Allowed: above 0.

**Result:** An `AirState` with `t_dry_bulb`, `pressure`, `rel_hum`, `hum_ratio` (kg/kg dry air), `specific_hum` (kg/kg moist air), `t_wet_bulb`, `t_dew_point`, `vap_pres` (Pa), `vapor_pressure_deficit` (Pa), `enthalpy` (J/kg dry air), `volume` (m3/kg dry air), `density` (kg moist air/m3) and `degree_of_saturation`.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- An input is outside its range. The error kind is `out_of_range`, and the error names the input.

**Method:** It calls `calc_from_rel_hum`, `calc_from_t_dew_point` or `calc_from_t_wet_bulb`, then `specific_hum_from_hum_ratio`, `vapor_pressure_deficit` and `moist_air_density`.

**With an uncertainty:** `air_state_u` takes a `Measured` for each input and gives a standard deviation for each field.

**Sources:** method `docs/methods/whole_task.md#air_state`.

## Comfort indices

Languages with these functions: Rust, C, Go, Ada, WebAssembly (the wasm module has them as exports; see `docs/wasm.md`) and Excel (the 12 double precision functions; see `docs/excel.md`; the `_f32` forms and `_u` forms are not in Excel).

Languages with the `_u` forms and `mix_streams_u` and `coil_loads_u`: Rust, C, Go, Ada, WebAssembly (JavaScript), Excel (the add-in), Python, C#, Java, R, Fortran and MATLAB/Octave. COBOL, Perl and the Excel XLL do not have them; see the page of each language. In Go they are `HeatIndexFU` and the like; in Ada they are in `Ricemath_Psychro.Comfort_Uncertain` (the processes use IP units); in JavaScript they are `psy.uncertain.<name>`; in the Excel add-in they are `PSYCHRO.<NAME>_U` and give rows of value and std_dev. No function of this group takes a callback.

These functions are in the module `comfort`. Relative humidity is a fraction from 0 to 1. Each has an `f32` form in `comfort::single`. The heat index, wind chill and humidex also have `_u` forms (`heat_index_f_u`, `heat_index_c_u`, `wind_chill_f_u`, `wind_chill_c_u`, `humidex_u`, `humidex_from_rh_u`): they take measured numbers and one extra `fit_uncertainty` (0 for none) that is added in quadrature.

### heat_index_f

**In plain words:** Tells you how hot the air feels when it is warm and humid. Use it for a weather station or a work-safety log.

**Inputs:**

- `t_f`: air temperature, in degF. Allowed: 80 or more.
- `rel_hum`: relative humidity as a fraction. Allowed: 0.4 to 1.

**Result:** Heat index, in degF.

**It fails when:**

- `t_f` is below 80 or `rel_hum` is below 0.4 (the fitted range). The error kind is `out_of_range`.
- `rel_hum` is above 1 or below 0. The error kind is `out_of_range`.

**Method:** It evaluates the nine-term fit of the US National Weather Service. The fit is stated to be within about 1.3 degF.

**Example:** `heat_index_f(t_f, rel_hum)`: `heat_index_f(90.0, 0.85)` gives 117.47 degF.

**How it fits:** See also [heat_index_c](#heat_index_c), [heat_index_f_or_air](#heat_index_f_or_air).

**Sources:** method `docs/methods/comfort.md#heat_index_f`; US National Weather Service (n.d.), NWS heat index page; heat-index equation in degF and the fit error of 1.3 degF; known through an unnamed copy of the page (src/comfort.rs does not name it).

### heat_index_c

**In plain words:** The same 'feels like' heat value, with the temperature in degC.

**Inputs:**

- `t_c`: air temperature, in degC. Allowed: 26.67 (80 degF) or more.
- `rel_hum`: relative humidity as a fraction. Allowed: 0.4 to 1.

**Result:** Heat index, in degC.

**It fails when:**

- `t_c` is below 26.67 or `rel_hum` is below 0.4. The error kind is `out_of_range`.
- An input is NaN or infinite. The error kind is `non_finite`.

**Method:** It uses the published fit for degC. The coefficients are rounded, so the result differs from the degF form by less than 1e-6 K.

**Example:** `heat_index_c(t_c, rel_hum)`: `heat_index_c(35.0, 0.6)` gives 45.05 degC.

**How it fits:** See also [heat_index_f](#heat_index_f), [heat_index_c_or_air](#heat_index_c_or_air).

**Sources:** method `docs/methods/comfort.md#heat_index_c`; Wikipedia contributors (n.d.), Heat index; fitted range and the coefficients for degrees Celsius; known through an unnamed copy of the page (src/comfort.rs does not name it).

### heat_index_f_or_air

**In plain words:** Gives the heat index in degF, or the air temperature when the heat index does not apply.

**Inputs:**

- `t_f`: air temperature, in degF.
- `rel_hum`: relative humidity as a fraction, 0 to 1.

**Result:** Heat index, or `t_f` outside the fitted range.

**It fails when:**

- An input is NaN or infinite, or `rel_hum` is outside 0 to 1.

**Method:** Same formula as heat_index_f, without the range error.

**Example:** `heat_index_f_or_air(t_f, rel_hum)`: `heat_index_f_or_air(70.0, 0.85)` gives 70.0.

**How it fits:** See also [heat_index_f](#heat_index_f), [heat_index_in_fitted_range](#heat_index_in_fitted_range).

**Sources:** method `docs/methods/comfort.md#heat_index_f_or_air`.

### heat_index_c_or_air

**In plain words:** Gives the heat index in degC, or the air temperature when the heat index does not apply.

**Inputs:**

- `t_c`: air temperature, in degC.
- `rel_hum`: relative humidity as a fraction, 0 to 1.

**Result:** Heat index, or `t_c` outside the fitted range.

**It fails when:**

- An input is NaN or infinite, or `rel_hum` is outside 0 to 1.

**Method:** Same formula as heat_index_c, without the range error.

**Example:** `heat_index_c_or_air(t_c, rel_hum)`: `heat_index_c_or_air(20.0, 0.6)` gives 20.0.

**How it fits:** See also [heat_index_c](#heat_index_c), [heat_index_in_fitted_range](#heat_index_in_fitted_range).

**Sources:** method `docs/methods/comfort.md#heat_index_c_or_air`.

### heat_index_in_fitted_range

**In plain words:** Tells you whether the heat index formula applies to a temperature and humidity.

**Inputs:**

- `t_f`: air temperature, in degF.
- `rel_hum`: relative humidity as a fraction.

**Result:** `true` when `t_f` is 80 or more and `rel_hum` is 0.4 or more.

**It fails when:**

- It does not fail. A NaN gives `false`.

**Method:** It compares the two inputs with the limits of the fit.

**Example:** `heat_index_in_fitted_range(t_f, rel_hum)`: `heat_index_in_fitted_range(80.0, 0.4)` gives `true`.

**How it fits:** See also [heat_index_f](#heat_index_f).

**Sources:** method `docs/methods/comfort.md#heat_index_in_fitted_range`.

### wind_chill_f

**In plain words:** Tells you how cold the air feels with the wind. Use it for cold-weather displays.

**Inputs:**

- `t_f`: air temperature, in degF. Allowed: 50 or less.
- `v_mph`: wind speed, in miles per hour. Allowed: more than 3.

**Result:** Wind chill, in degF.

**It fails when:**

- `t_f` is above 50 or `v_mph` is 3 or less. The error kind is `out_of_range`.
- An input is NaN or infinite. The error kind is `non_finite`.

**Method:** It evaluates the formula of the US National Weather Service.

**Example:** `wind_chill_f(t_f, v_mph)`: `wind_chill_f(0.0, 15.0)` gives -19.40 degF.

**How it fits:** See also [wind_chill_c](#wind_chill_c), [wind_chill_f_or_air](#wind_chill_f_or_air).

**Sources:** method `docs/methods/comfort.md#wind_chill_f`; US National Weather Service (n.d.), NWS wind chill chart page; wind chill equation; known through an unnamed copy of the page (src/comfort.rs does not name it).

### wind_chill_f_or_air

**In plain words:** Gives the wind chill in degF, or the air temperature when the wind chill does not apply.

**Inputs:**

- `t_f`: air temperature, in degF.
- `v_mph`: wind speed, in miles per hour.

**Result:** Wind chill, or `t_f` outside the valid range.

**It fails when:**

- An input is NaN or infinite.

**Method:** Same formula as wind_chill_f, without the range error.

**Example:** `wind_chill_f_or_air(t_f, v_mph)`: `wind_chill_f_or_air(60.0, 15.0)` gives 60.0.

**How it fits:** See also [wind_chill_f](#wind_chill_f).

**Sources:** method `docs/methods/comfort.md#wind_chill_f_or_air`.

### wind_chill_c

**In plain words:** The same wind chill, with the temperature in degC and the wind in km/h.

**Inputs:**

- `t_c`: air temperature, in degC. Allowed: 10 or less.
- `v_kmh`: wind speed, in km/h. Allowed: more than 4.828032.

**Result:** Wind chill, in degC.

**It fails when:**

- `t_c` is above 10 or `v_kmh` is too low. The error kind is `out_of_range`.
- An input is NaN or infinite. The error kind is `non_finite`.

**Method:** It converts the units exactly (1 mph is 1.609344 km/h), uses the degF formula and converts the result back.

**Example:** `wind_chill_c(t_c, v_kmh)`: `wind_chill_c(-10.0, 30.0)` gives -19.49 degC.

**How it fits:** See also [wind_chill_f](#wind_chill_f), [wind_chill_c_or_air](#wind_chill_c_or_air).

**Sources:** method `docs/methods/comfort.md#wind_chill_c`; US National Weather Service (n.d.), NWS wind chill chart page; wind chill equation; known through an unnamed copy of the page (src/comfort.rs does not name it).

### wind_chill_c_or_air

**In plain words:** Gives the wind chill in degC, or the air temperature when the wind chill does not apply.

**Inputs:**

- `t_c`: air temperature, in degC.
- `v_kmh`: wind speed, in km/h.

**Result:** Wind chill, or `t_c` outside the valid range.

**It fails when:**

- An input is NaN or infinite.

**Method:** Same formula as wind_chill_c, without the range error.

**Example:** `wind_chill_c_or_air(t_c, v_kmh)`: `wind_chill_c_or_air(20.0, 30.0)` gives 20.0.

**How it fits:** See also [wind_chill_c](#wind_chill_c).

**Sources:** method `docs/methods/comfort.md#wind_chill_c_or_air`.

### humidex

**In plain words:** Tells you how hot and humid the air feels in the Canadian humidex scale.

**Inputs:**

- `t_c`: air temperature, in degC.
- `dew_point_c`: dew point, in degC. Allowed: above -273.15 and not above `t_c`.

**Result:** Humidex (a number on a degC-like scale).

**It fails when:**

- `dew_point_c` is above `t_c`. The error kind is `inconsistent_inputs`.
- `dew_point_c` is at or below -273.15. The error kind is `out_of_range`.
- An input is NaN or infinite. The error kind is `non_finite`.

**Method:** It adds 0.5555 times the vapour pressure above 10 hPa to the temperature. The vapour pressure has its own formula, not the saturation function of the crate.

**Example:** `humidex(t_c, dew_point_c)`: `humidex(30.0, 15.0)` gives 33.97.

**How it fits:** See also [humidex_from_rh](#humidex_from_rh), [humidex_band](#humidex_band).

**Sources:** method `docs/methods/comfort.md#humidex`; Wikipedia contributors (n.d.), Humidex; humidex equation; known through an unnamed copy of the page (src/comfort.rs does not name it); Masterton and Richardson (1979), Title not recorded here; the work is named only by the Wikipedia article Humidex; missing; not read.

### humidex_from_rh

**In plain words:** The humidex from a temperature and a relative humidity.

**Inputs:**

- `t_c`: air temperature, in degC.
- `rel_hum`: relative humidity as a fraction, 0 to 1.

**Result:** Humidex.

**It fails when:**

- The errors of the dew-point function and of humidex. A relative humidity outside 0 to 1 is `out_of_range`.

**Method:** It finds the dew point with t_dew_point_from_rel_hum and then calls humidex.

**Example:** `humidex_from_rh(t_c, rel_hum)`: `humidex_from_rh(30.0, 0.5)` gives a value above 30.

**How it fits:** See also [humidex](#humidex), [t_dew_point_from_rel_hum](#t_dew_point_from_rel_hum).

**Sources:** method `docs/methods/comfort.md#humidex_from_rh`.

### humidex_band

**In plain words:** Puts a humidex value into one of five ranges.

**Inputs:**

- `h`: a humidex value.

**Result:** One of `Under20`, `From20To29`, `From30To39`, `From40To45`, `Over45`.

**It fails when:**

- It does not fail. A NaN gives `Under20`.

**Method:** It compares the value with 20, 30, 40 and 45. No health advice is given.

**Example:** `humidex_band(h)`: `humidex_band(33.9)` gives `From30To39`.

**How it fits:** See also [humidex](#humidex).

**Sources:** method `docs/methods/comfort.md#humidex_band`; Wikipedia contributors (n.d.), Humidex; humidex bands; known through an unnamed copy of the page (src/comfort.rs does not name it).

## Air-conditioning processes

These functions are in the `process` module of the Rust crate (SI units; `process::ip` has the same names in IP units). The WebAssembly module has the 20 forms as exports with the suffix `_si` or `_ip` (for example `mix_streams_si`). Ada has the IP forms; the SI forms are not offered in Ada, because the Ada SI package has no enthalpy, wet-bulb or volume function. Each flow is a flow of DRY air, in kg/s. The balances for dry air, water and energy are derived for this crate at constant pressure; no handbook was read. Excel has the 20 forms: `PSYCHRO.MIX_STREAMS` is `mix_streams_ip` and `PSYCHRO.SI_MIX_STREAMS` is `mix_streams_si` (see `docs/excel.md`).

### mix_streams

**In plain words:** Mixes two air streams and gives the state of the mixture. Use it for return air and outside air.

**Inputs:** `m1`, `m2` (dry-air flows, kg/s, above 0); `t1`, `t2` (degC); `w1`, `w2` (humidity ratios, kg/kg, 0 or more); `pressure` (Pa, above 0).

**Result:** A `MixResult` with the dry-air flow, the dry-bulb temperature, the humidity ratio, the enthalpy, the relative humidity and `fog`. When `fog` is true, liquid water forms; the state shown is the formal one and the true final state is not computed.

**It fails when:** a flow is 0 or below, a humidity ratio is below 0, the pressure is 0 or below, or a number is not finite.

**Example:**

```rust
use ricemath_psychro::process;
let r = process::mix_streams(1.0, 5.0, 0.004, 1.0, 25.0, 0.010, 101_325.0)?;
assert!((r.hum_ratio - 0.007).abs() < 1e-15);
```

**With an uncertainty:** `mix_streams_u` (inputs independent; first-order, central differences).

**Sources:** method `docs/methods/process.md#mix_streams`.

### mix_fraction_for_temperature

**In plain words:** Finds the share of stream 1 in the mixture that gives a wanted temperature.

**Inputs:** `t1`, `w1`, `t2`, `w2`, `t_target` (degC) and `pressure` (Pa).

**Result:** The dry-air mass fraction of stream 1, from 0 to 1.

**It fails when:** `t_target` is outside the two stream temperatures, or `t1` equals `t2`.

**Example:**

```rust
use ricemath_psychro::process;
let f = process::mix_fraction_for_temperature(30.0, 0.012, 10.0, 0.004, 20.0, 101_325.0)?;
assert!(f > 0.4 && f < 0.6);
```

**Sources:** method `docs/methods/process.md#mix_fraction_for_temperature`.

### mix_fraction_for_humidity

**In plain words:** Finds the share of stream 1 that gives a wanted humidity ratio: `(w_target - w2) / (w1 - w2)`.

**Inputs:** `w1`, `w2`, `w_target` (kg/kg).

**Result:** The dry-air mass fraction of stream 1, from 0 to 1.

**It fails when:** `w_target` is outside the two streams, or `w1` equals `w2`.

**Example:**

```rust
use ricemath_psychro::process;
assert!((process::mix_fraction_for_humidity(0.010, 0.004, 0.008)? - 2.0 / 3.0).abs() < 1e-15);
```

**Sources:** method `docs/methods/process.md#mix_fraction_for_humidity`.

### sensible_heat

**In plain words:** The heat to warm or cool air when its humidity ratio does not change, in W for a flow in kg/s.

**Inputs:** `m` (kg/s), `t_in`, `t_out` (degC), `w` (kg/kg), `pressure` (Pa).

**Result:** `m (h(t_out, w) - h(t_in, w))`; positive for heating.

**It fails when:** `w` is below 0 or the pressure is 0 or below.

**Example:**

```rust
use ricemath_psychro::process;
let q = process::sensible_heat(1.0, 10.0, 20.0, 0.005, 101_325.0)?;
assert!(q > 10_000.0);
```

**Sources:** method `docs/methods/process.md#sensible_heat`.

### coil_loads

**In plain words:** The condensate and the heat taken out by a cooling coil that also dries the air, split into a sensible and a latent part.

**Inputs:** `m` (kg/s), `t_in`, `w_in`, `t_out`, `w_out`, `t_condensate` (degC).

**Result:** `CoilLoads`: condensate flow, total, sensible, latent and sensible heat ratio. The split is a convention: the sensible part is the cooling at the outlet humidity ratio. The condensate enthalpy uses 4186 J/(kg K), a round value that is not from a read source.

**It fails when:** a flow is 0 or below, a humidity ratio is below 0, or `w_out` is above `w_in`.

**Example:**

```rust
use ricemath_psychro::process;
let c = process::coil_loads(1.0, 30.0, 0.0140, 12.0, 0.0085, 12.0)?;
assert!((c.condensate_flow - 0.0055).abs() < 1e-15);
```

**With an uncertainty:** `coil_loads_u`.

**Sources:** method `docs/methods/process.md#coil_loads`.

### humidify_steam

**In plain words:** The state of the air after steam is added. You give the specific enthalpy of the steam in the reference state of the crate (liquid water at 0 degC is 0); the crate has no steam table.

**Inputs:** `m`, `steam_flow` (kg/s), `t_in` (degC), `w_in` (kg/kg), `steam_enthalpy` (J/kg), `pressure` (Pa).

**Result:** A `ProcessState` with temperature, humidity ratio, enthalpy and relative humidity.

**It fails when:** `m` is 0 or below, the steam flow or humidity ratio is below 0, or a number is not finite.

**Example:**

```rust
use ricemath_psychro::process;
let s = process::humidify_steam(1.0, 20.0, 0.005, 0.002, 2.676e6, 101_325.0)?;
assert!((s.hum_ratio - 0.007).abs() < 1e-15);
```

**Sources:** method `docs/methods/process.md#humidify_steam`.

### humidify_adiabatic

**In plain words:** The state after a spray or pad humidifier or a direct evaporative cooler. The wet-bulb temperature stays constant.

**Inputs:** `t_in` (degC), `w_in` (kg/kg), `effectiveness` (0 to 1), `pressure` (Pa).

**Result:** A `ProcessState`; `t_out = t_in - effectiveness (t_in - t_wb)`.

**It fails when:** the effectiveness is outside 0 to 1, or the humidity ratio is below 0.

**Example:**

```rust
use ricemath_psychro::process;
let s = process::humidify_adiabatic(35.0, 0.010, 0.8, 101_325.0)?;
assert!(s.t_dry_bulb < 35.0);
```

**Sources:** method `docs/methods/process.md#humidify_adiabatic`.

### coil_bypass

**In plain words:** The air state after a coil with a bypass factor: a share of the air passes the coil unchanged, the rest leaves saturated at the apparatus dew point. Textbooks often define the factor with temperatures, and then the values differ a little.

**Inputs:** `t_in` (degC), `w_in` (kg/kg), `t_apparatus_dew_point` (degC), `bypass_factor` (0 to 1), `pressure` (Pa).

**Result:** A `ProcessState`. Factor 1 gives the inlet air; factor 0 gives the saturated air.

**It fails when:** the bypass factor is outside 0 to 1, or the humidity ratio is below 0.

**Example:**

```rust
use ricemath_psychro::process;
let s = process::coil_bypass(28.0, 0.012, 8.0, 0.2, 101_325.0)?;
assert!(s.t_dry_bulb > 8.0 && s.t_dry_bulb < 28.0);
```

**Sources:** method `docs/methods/process.md#coil_bypass`.

### bypass_factor_of

**In plain words:** The bypass factor from enthalpies: `(h_out - h_adp) / (h_in - h_adp)`.

**Inputs:** `h_in`, `h_out`, `h_adp` (J/kg of dry air).

**Result:** The factor, without a unit.

**It fails when:** `h_in` equals `h_adp`.

**Example:**

```rust
use ricemath_psychro::process;
assert_eq!(process::bypass_factor_of(80_000.0, 40_000.0, 30_000.0)?, 0.2);
```

**Sources:** method `docs/methods/process.md#bypass_factor_of`.

### dry_air_mass_flow

**In plain words:** Turns a volume flow of moist air into a flow of dry air: `volume_flow / v`.

**Inputs:** `volume_flow` (m3/s, above 0), `t` (degC), `w` (kg/kg), `pressure` (Pa).

**Result:** The dry-air flow, in kg/s.

**It fails when:** the volume flow is 0 or below, the humidity ratio is below 0, or the pressure is 0 or below.

**Example:**

```rust
use ricemath_psychro::process;
let m = process::dry_air_mass_flow(1.0, 20.0, 0.005, 101_325.0)?;
assert!(m > 1.1 && m < 1.2);
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

**Sources:** method `docs/methods/process.md#dry_air_mass_flow`.
