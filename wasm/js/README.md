# @ricemath/psychro, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-psychro/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-psychro/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-psychro/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-psychro/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-psychro/blob/main/docs/c-api.md) | [Ada](https://github.com/ricemath/ricemath-psychro/blob/main/docs/ada.md) | [Excel](https://github.com/ricemath/ricemath-psychro/blob/main/docs/excel.md) | [R](https://github.com/ricemath/ricemath-psychro/blob/main/r/README.md) | [COBOL](https://github.com/ricemath/ricemath-psychro/blob/main/cobol/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-psychro/blob/main/csharp/README.md) | [Perl](https://github.com/ricemath/ricemath-psychro/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-psychro/blob/main/java/README.md) | [Fortran](https://github.com/ricemath/ricemath-psychro/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-psychro/blob/main/docs/matlab.md) | [Kotlin](https://github.com/ricemath/ricemath-psychro/blob/main/kotlin/README.md) | [PHP](https://github.com/ricemath/ricemath-psychro/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-psychro/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-psychro/blob/main/vb/README.md)

Air always holds some water. `ricemath-psychro` is a library that does the sums about air and the water in it. These sums have the name psychrometrics. You give the library a few facts, such as the air temperature and the relative humidity. It gives you other facts, such as the temperature at which water starts to drop out of the air. People who design heating and cooling systems use it, and so do people who work on weather, greenhouses and drying rooms. For example, a room is at 25 degrees Celsius with 50 % relative humidity. Water starts to drop on any surface in that room that is colder than 13.9 degrees Celsius, so you know if a cold pipe will get wet. The page for JavaScript and TypeScript is [ricemath.com/psychro/wasm.html](https://ricemath.com/psychro/wasm.html).

The package runs in Node and in a browser. It has TypeScript types. It is a WebAssembly module with a small JavaScript wrapper. The wrapper computes nothing.

## Install

```sh
npm install @ricemath/psychro
```

- Supported: Node 22 or later, and any browser that runs WebAssembly.
- The package is an ES module only. Use `import`, not `require`.
- The package has no dependencies.
- The import line is `import { load } from "@ricemath/psychro";`

## Quick start

**Node.** Load the module once. Then call a function by its name.

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const air = psy.call("calc_from_rel_hum", "si", { t_dry_bulb: 25, rel_hum: 0.5, pressure: 101325 });
console.log(air.hum_ratio);
console.log(air.t_wet_bulb);
console.log(air.t_dew_point);
```

```text
0.009881043690749587
17.889342251605253
13.86397326950961
```

**Browser.** Call `load()` with no argument. It fetches `psychro.wasm` from the folder of `psychro.js`.
A bundler can move the `.wasm` file. Then fetch the file yourself and pass the bytes or a `WebAssembly.Module`:

```js
import { load } from "@ricemath/psychro";

const url = "/assets/psychro.wasm"; // the new place of the file
const psy = await load(await (await fetch(url)).arrayBuffer());
// or: await load(await WebAssembly.compileStreaming(fetch(url)));
```

**An error.** A value that is out of range throws `PsychroError`. This program prints the code, the kind and the name of the input:

```js
import { load, PsychroError } from "@ricemath/psychro";

const psy = await load();
try {
  psy.call("sat_vap_pres", "si", { t_dry_bulb: 500 });
} catch (e) {
  if (!(e instanceof PsychroError)) throw e;
  console.log(e.code, e.kind, e.input);
}
```

```text
1 out_of_range t_dry_bulb
```

## Functions

The package has 45 functions. Each one takes a variant, `"si"` or `"ip"`.
SI units are degrees Celsius, pascals, kilograms and metres. IP units are degrees Fahrenheit, pounds per square inch, pounds and feet.
The tables below show the SI units. Four temperature-scale functions exist in one variant only.

Other exports:

| Export | Role |
|---|---|
| `load(source?)` | Returns a promise of a `Psychro` object. With no argument it loads the packaged `psychro.wasm`. |
| `psy.call(name, variant, inputs)` | Calculates in f64. Returns a frozen object of output name to number. |
| `psy.call32(name, variant, inputs)` | Calculates with f32 inputs and rounds the result once to f32. |
| `psy.has(name, variant)` | Tells if the function has the variant. |
| `psy.names` | The 45 function names. |
| `psy.functions` | For each name: `index`, `name`, `inputs`, `outputs` and `variants`. |
| `psy.exports` | The raw exports of the WebAssembly instance. |
| `CODE` | The frozen map of error codes. |
| `PsychroError` | The error class. |

Index of the functions:

| Function | What it tells you |
|---|---|
| [`calc_from_rel_hum`](#calc_from_rel_hum) | Gives you the whole moist-air state in one call, when you know the temperature, the relative humidity and the pressure. |
| [`calc_from_t_dew_point`](#calc_from_t_dew_point) | Gives you the whole moist-air state in one call, when you know the temperature, the dew point and the pressure. |
| [`calc_from_t_wet_bulb`](#calc_from_t_wet_bulb) | Gives you the whole moist-air state in one call, when you know the dry-bulb and wet-bulb temperatures and the pressure. |
| [`degree_of_saturation`](#degree_of_saturation) | Tells you how full of water the air is, compared with full air at the same temperature and pressure. |
| [`dry_air_density`](#dry_air_density) | Tells you the mass of 1 m3 of dry air, at a temperature and a pressure. |
| [`dry_air_enthalpy`](#dry_air_enthalpy) | Tells you the heat content of 1 kg of dry air at a temperature. |
| [`dry_air_volume`](#dry_air_volume) | Tells you how much space 1 kg of dry air takes, at a temperature and a pressure. |
| [`hum_ratio_from_enthalpy_and_t_dry_bulb`](#hum_ratio_from_enthalpy_and_t_dry_bulb) | Tells you the humidity ratio when you know the heat content and the air temperature. |
| [`hum_ratio_from_rel_hum`](#hum_ratio_from_rel_hum) | Tells you how many kg of water the air holds for each kg of dry air, when you know the temperature, the relative humidity and the pressure. |
| [`hum_ratio_from_specific_hum`](#hum_ratio_from_specific_hum) | Changes a specific humidity into a humidity ratio. |
| [`hum_ratio_from_t_dew_point`](#hum_ratio_from_t_dew_point) | Tells you the humidity ratio of the air when you know its dew point and the pressure. |
| [`hum_ratio_from_t_wet_bulb`](#hum_ratio_from_t_wet_bulb) | Tells you the humidity ratio when you know the dry-bulb and wet-bulb temperatures and the pressure. |
| [`hum_ratio_from_vap_pres`](#hum_ratio_from_vap_pres) | Tells you how many kg of water the air holds for each kg of dry air, when you know the vapour pressure. |
| [`moist_air_density`](#moist_air_density) | Tells you the mass of 1 m3 of moist air, water included. |
| [`moist_air_enthalpy`](#moist_air_enthalpy) | Tells you the heat content of moist air, for each kg of dry air in it. |
| [`moist_air_volume`](#moist_air_volume) | Tells you how much space moist air takes, for each kg of dry air in it. |
| [`rel_hum_from_hum_ratio`](#rel_hum_from_hum_ratio) | Tells you the relative humidity when you know how much water the air holds by mass. |
| [`rel_hum_from_t_dew_point`](#rel_hum_from_t_dew_point) | Tells you the relative humidity when you know the air temperature and the dew point. |
| [`rel_hum_from_t_wet_bulb`](#rel_hum_from_t_wet_bulb) | Tells you the relative humidity when you know the dry-bulb and wet-bulb temperatures and the pressure. |
| [`rel_hum_from_vap_pres`](#rel_hum_from_vap_pres) | Tells you how full of water the air is, as a fraction, when you know the vapour pressure. |
| [`sat_air_enthalpy`](#sat_air_enthalpy) | Tells you the heat content of air that is full of water, at a given temperature and pressure. |
| [`sat_hum_ratio`](#sat_hum_ratio) | Tells you the most water that air can carry, in kg per kg of dry air, at a given temperature and pressure. |
| [`sat_vap_pres`](#sat_vap_pres) | Tells you the most water vapour that air can hold at a given temperature, written as a pressure. |
| [`sea_level_pressure`](#sea_level_pressure) | Tells you what the pressure would be at sea level, when you know the pressure at your height. |
| [`specific_hum_from_hum_ratio`](#specific_hum_from_hum_ratio) | Changes a humidity ratio into a specific humidity. |
| [`standard_atm_pressure`](#standard_atm_pressure) | Tells you the air pressure of a standard atmosphere at a height above sea level. |
| [`standard_atm_temperature`](#standard_atm_temperature) | Tells you the air temperature of a standard atmosphere at a height above sea level. |
| [`station_pressure`](#station_pressure) | Tells you the pressure that a barometer shows at your height, when you know the sea-level pressure of a weather report. |
| [`t_celsius_from_t_kelvin`](#t_celsius_from_t_kelvin) | Changes a temperature from kelvin to degrees Celsius. |
| [`t_dew_point_from_hum_ratio`](#t_dew_point_from_hum_ratio) | Tells you the dew point when you know how much water the air holds by mass. |
| [`t_dew_point_from_rel_hum`](#t_dew_point_from_rel_hum) | Tells you the temperature at which the air starts to drop water, when you know the temperature and the relative humidity. |
| [`t_dew_point_from_t_wet_bulb`](#t_dew_point_from_t_wet_bulb) | Tells you the dew point when you know the dry-bulb and wet-bulb temperatures and the pressure. |
| [`t_dew_point_from_vap_pres`](#t_dew_point_from_vap_pres) | Tells you the dew point when you know the vapour pressure. |
| [`t_dry_bulb_from_enthalpy_and_hum_ratio`](#t_dry_bulb_from_enthalpy_and_hum_ratio) | Tells you the air temperature when you know the heat content and the humidity ratio. |
| [`t_dry_bulb_from_moist_air_volume_and_hum_ratio`](#t_dry_bulb_from_moist_air_volume_and_hum_ratio) | Tells you the air temperature when you know the volume of the air and the humidity ratio. |
| [`t_fahrenheit_from_t_rankine`](#t_fahrenheit_from_t_rankine) | Changes a temperature from degrees Rankine to degrees Fahrenheit. |
| [`t_kelvin_from_t_celsius`](#t_kelvin_from_t_celsius) | Changes a temperature from degrees Celsius to kelvin. |
| [`t_rankine_from_t_fahrenheit`](#t_rankine_from_t_fahrenheit) | Changes a temperature from degrees Fahrenheit to degrees Rankine. |
| [`t_wet_bulb_from_hum_ratio`](#t_wet_bulb_from_hum_ratio) | Tells you what a wet-bulb thermometer would show, when you know how much water the air holds by mass. |
| [`t_wet_bulb_from_rel_hum`](#t_wet_bulb_from_rel_hum) | Tells you what a wet-bulb thermometer would show, when you know the temperature, the relative humidity and the pressure. |
| [`t_wet_bulb_from_t_dew_point`](#t_wet_bulb_from_t_dew_point) | Tells you what a wet-bulb thermometer would show, when you know the dew point. |
| [`vap_pres_from_hum_ratio`](#vap_pres_from_hum_ratio) | Tells you the vapour pressure of the air when you know the humidity ratio and the air pressure. |
| [`vap_pres_from_rel_hum`](#vap_pres_from_rel_hum) | Tells you how much water vapour the air holds, as a pressure, when you know the temperature and the relative humidity. |
| [`vap_pres_from_t_dew_point`](#vap_pres_from_t_dew_point) | Tells you how much water vapour the air holds when you know its dew point. |
| [`vapor_pressure_deficit`](#vapor_pressure_deficit) | Tells you how much more water vapour the air could still take. |

Words to know:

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
- **Moist-air state**: all the main properties of one sample of air. The library collects them in one object.
- **Error**: the answer of a function when it cannot give a result. It has a kind and the name of the bad input. No function stops the program.
- **NaN**: "not a number". It is a value that a computer gives for a sum that has no answer.
- **Bisection**: a search method. It halves an interval again and again until it finds the answer.

### `air_state`

**In plain words:** Gives the whole state of the air in one call: `psy.air_state({ t_dry_bulb, pressure, rel_hum })`, with `t_dew_point` or `t_wet_bulb` in place of `rel_hum`.

**Inputs:** one object. `t_dry_bulb` in degC, `pressure` in Pa, and exactly one of `rel_hum` (a fraction), `t_dew_point` (degC) or `t_wet_bulb` (degC). All are plain numbers: a caller with measured inputs uses the uncertain forms of `calc_from_rel_hum`, `calc_from_t_dew_point` and `calc_from_t_wet_bulb`.

**Result:** a frozen plain object with the 13 fields `t_dry_bulb`, `pressure`, `rel_hum`, `hum_ratio`, `specific_hum`, `t_wet_bulb`, `t_dew_point`, `vap_pres`, `vapor_pressure_deficit`, `enthalpy`, `volume`, `density` and `degree_of_saturation`. No field is absent.

**It fails when:** an input is not finite or out of range (a `PsychroError` whose `input` names the argument), or when not exactly one of the three second values is given (`TypeError`).

**Method:** It calls the Rust function `air_state` in the module.

### `calc_from_rel_hum`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the relative humidity and the pressure. Use it when you need many properties at once.

- **Call:** `psy.call("calc_from_rel_hum", "si", inputs)` returns the result in f64. `psy.call32("calc_from_rel_hum", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `number` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `rel_hum` | `number` | 1 | relative humidity, as a fraction (0.5 means 50 %) | 0 to 1 |
| `pressure` | `number` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `hum_ratio` | `number` | kg/kg | Humidity ratio, mass of water per mass of dry air |
| `t_wet_bulb` | `number` | degC | Wet-bulb temperature |
| `t_dew_point` | `number` | degC | Dew-point temperature |
| `rel_hum` | `number` | 1 | Your input, returned unchanged. |
| `vap_pres` | `number` | Pa | Partial pressure of water vapour in moist air |
| `moist_air_enthalpy` | `number` | J/kg | Enthalpy of moist air per mass of dry air |
| `moist_air_volume` | `number` | m3/kg | Specific volume of moist air per mass of dry air |
| `degree_of_saturation` | `number` | 1 | Degree of saturation, humidity ratio over saturated humidity ratio |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - An input is outside its range, or the dew point of the state is below -100. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - The vapour pressure is not below `pressure`. The error kind is `inconsistent_inputs`. Pass inputs that agree with each other.
  - The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. This is very rare. Change the inputs a little.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("calc_from_rel_hum", "si", { t_dry_bulb: 25, rel_hum: 0.5, pressure: 101325 });
console.log(result);
```

```text
{
  hum_ratio: 0.009881043690749587,
  t_wet_bulb: 17.889342251605253,
  t_dew_point: 13.86397326950961,
  rel_hum: 0.5,
  vap_pres: 1584.6082350718082,
  moist_air_enthalpy: 50321.95880218457,
  moist_air_volume: 0.8580432638526019,
  degree_of_saturation: 0.49205633641982044
}
```

- **Method:** It calls the single functions in order and collects the results in one state.

### `calc_from_t_dew_point`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the dew point and the pressure. Use it when you need many properties at once.

- **Call:** `psy.call("calc_from_t_dew_point", "si", inputs)` returns the result in f64. `psy.call32("calc_from_t_dew_point", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `number` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `t_dew_point` | `number` | degC | dew-point temperature (the temperature at which the air starts to drop water) | -100 to 200, and not above the dry-bulb temperature |
| `pressure` | `number` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `hum_ratio` | `number` | kg/kg | Humidity ratio, mass of water per mass of dry air |
| `t_wet_bulb` | `number` | degC | Wet-bulb temperature |
| `t_dew_point` | `number` | degC | Your input, returned unchanged. |
| `rel_hum` | `number` | 1 | Relative humidity, fraction |
| `vap_pres` | `number` | Pa | Partial pressure of water vapour in moist air |
| `moist_air_enthalpy` | `number` | J/kg | Enthalpy of moist air per mass of dry air |
| `moist_air_volume` | `number` | m3/kg | Specific volume of moist air per mass of dry air |
| `degree_of_saturation` | `number` | 1 | Degree of saturation, humidity ratio over saturated humidity ratio |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - A temperature is outside -100 to 200, or `pressure` is 0 or below. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - `t_dew_point` is above `t_dry_bulb`, or the saturation pressure at the dew point is not below `pressure`. The error kind is `inconsistent_inputs`. Pass inputs that agree with each other.
  - The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. This is very rare. Change the inputs a little.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("calc_from_t_dew_point", "si", { t_dry_bulb: 25, t_dew_point: 14, pressure: 101325 });
console.log(result);
```

```text
{
  hum_ratio: 0.00997012812743079,
  t_wet_bulb: 17.961519194896454,
  t_dew_point: 14,
  rel_hum: 0.5044367223460126,
  vap_pres: 1598.6691686042452,
  moist_air_enthalpy: 50548.901404629934,
  moist_air_volume: 0.8581642437404582,
  degree_of_saturation: 0.49649256430396727
}
```

- **Method:** It calls the single functions in order and collects the results in one state.

### `calc_from_t_wet_bulb`

**In plain words:** Gives you the whole moist-air state in one call, when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you need many properties at once.

- **Call:** `psy.call("calc_from_t_wet_bulb", "si", inputs)` returns the result in f64. `psy.call32("calc_from_t_wet_bulb", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `number` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `t_wet_bulb` | `number` | degC | wet-bulb temperature (what a thermometer with a wet cloth on its tip shows) | -100 to 200, and not above the dry-bulb temperature |
| `pressure` | `number` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `hum_ratio` | `number` | kg/kg | Humidity ratio, mass of water per mass of dry air |
| `t_wet_bulb` | `number` | degC | Your input, returned unchanged. |
| `t_dew_point` | `number` | degC | Dew-point temperature |
| `rel_hum` | `number` | 1 | Relative humidity, fraction |
| `vap_pres` | `number` | Pa | Partial pressure of water vapour in moist air |
| `moist_air_enthalpy` | `number` | J/kg | Enthalpy of moist air per mass of dry air |
| `moist_air_volume` | `number` | m3/kg | Specific volume of moist air per mass of dry air |
| `degree_of_saturation` | `number` | 1 | Degree of saturation, humidity ratio over saturated humidity ratio |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - A temperature is outside -100 to 200, `pressure` is 0 or below, or the dew point of the state is below -100. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - `t_wet_bulb` is above `t_dry_bulb`, or a saturation or vapour pressure is not below `pressure`. The error kind is `inconsistent_inputs`. Pass inputs that agree with each other.
  - The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. This is very rare. Change the inputs a little.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("calc_from_t_wet_bulb", "si", { t_dry_bulb: 25, t_wet_bulb: 18, pressure: 101325 });
console.log(result);
```

```text
{
  hum_ratio: 0.010017730012246363,
  t_wet_bulb: 18,
  t_dew_point: 14.072239248051606,
  rel_hum: 0.5068069530460323,
  vap_pres: 1606.180942776788,
  moist_air_enthalpy: 50670.167206197606,
  moist_air_volume: 0.8582288888221503,
  degree_of_saturation: 0.4988630435551578
}
```

- **Method:** It calls the single functions in order and collects the results in one state.

### `degree_of_saturation`

**In plain words:** Tells you how full of water the air is, compared with full air at the same temperature and pressure. The answer is 0 for dry air and 1 for full air.

- **Call:** `psy.call("degree_of_saturation", "si", inputs)` returns the result in f64. `psy.call32("degree_of_saturation", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `number` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `hum_ratio` | `number` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | `number` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `degree_of_saturation` | `number` | 1 | Degree of saturation, humidity ratio over saturated humidity ratio |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `t_dry_bulb` is outside -100 to 200, `hum_ratio` is negative, `pressure` is 0 or below, or the result overflows. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - The saturation pressure at `t_dry_bulb` is not below `pressure`. The error kind is `inconsistent_inputs`. Pass inputs that agree with each other.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("degree_of_saturation", "si", { t_dry_bulb: 25, hum_ratio: 0.01, pressure: 101325 });
console.log(result);
```

```text
{ degree_of_saturation: 0.49798012418513304 }
```

- **Method:** It divides the humidity ratio by the saturated humidity ratio.

### `dry_air_density`

**In plain words:** Tells you the mass of 1 m3 of dry air, at a temperature and a pressure. Use it to turn an air flow in volume into a flow in mass.

- **Call:** `psy.call("dry_air_density", "si", inputs)` returns the result in f64. `psy.call32("dry_air_density", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `number` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200 |
| `pressure` | `number` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `dry_air_density` | `number` | kg/m3 | Density of dry air |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `pressure` is 0 or below, `t_dry_bulb` is at or below -273.15, or the result overflows. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("dry_air_density", "si", { t_dry_bulb: 25, pressure: 101325 });
console.log(result);
```

```text
{ dry_air_density: 1.1839581498317484 }
```

- **Method:** It applies the ideal gas law to dry air.

### `dry_air_enthalpy`

**In plain words:** Tells you the heat content of 1 kg of dry air at a temperature. Use it to size heating or cooling.

- **Call:** `psy.call("dry_air_enthalpy", "si", inputs)` returns the result in f64. `psy.call32("dry_air_enthalpy", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `number` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `dry_air_enthalpy` | `number` | J/kg | Enthalpy of dry air |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - The result overflows. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("dry_air_enthalpy", "si", { t_dry_bulb: 25 });
console.log(result);
```

```text
{ dry_air_enthalpy: 25150 }
```

- **Method:** It multiplies the specific heat of dry air by the temperature.

### `dry_air_volume`

**In plain words:** Tells you how much space 1 kg of dry air takes, at a temperature and a pressure. Use it to size fans and ducts.

- **Call:** `psy.call("dry_air_volume", "si", inputs)` returns the result in f64. `psy.call32("dry_air_volume", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `number` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200 |
| `pressure` | `number` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `dry_air_volume` | `number` | m3/kg | Specific volume of dry air |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `pressure` is 0 or below, `t_dry_bulb` is at or below -273.15, or the result overflows. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("dry_air_volume", "si", { t_dry_bulb: 25, pressure: 101325 });
console.log(result);
```

```text
{ dry_air_volume: 0.8446244490500862 }
```

- **Method:** It applies the ideal gas law to dry air.

### `hum_ratio_from_enthalpy_and_t_dry_bulb`

**In plain words:** Tells you the humidity ratio when you know the heat content and the air temperature. Use it to undo a moist-air enthalpy calculation.

- **Call:** `psy.call("hum_ratio_from_enthalpy_and_t_dry_bulb", "si", inputs)` returns the result in f64. `psy.call32("hum_ratio_from_enthalpy_and_t_dry_bulb", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enthalpy` | `number` | J/kg | enthalpy of the moist air (heat content) per kg of dry air | no limit in the code; the tests cover -60000 to 2400000 |
| `t_dry_bulb` | `number` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `hum_ratio` | `number` | kg/kg | Humidity ratio, mass of water per mass of dry air |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `t_dry_bulb` is so low (below about -1344) that the latent term is not positive, or the result overflows. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("hum_ratio_from_enthalpy_and_t_dry_bulb", "si", { enthalpy: 50000, t_dry_bulb: 25 });
console.log(result);
```

```text
{ hum_ratio: 0.009754661432777234 }
```

- **Method:** It solves the enthalpy equation for the humidity ratio.

### `hum_ratio_from_rel_hum`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the temperature, the relative humidity and the pressure. Use it when a sensor gives relative humidity.

- **Call:** `psy.call("hum_ratio_from_rel_hum", "si", inputs)` returns the result in f64. `psy.call32("hum_ratio_from_rel_hum", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `number` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `rel_hum` | `number` | 1 | relative humidity, as a fraction (0.5 means 50 %) | 0 to 1 |
| `pressure` | `number` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `hum_ratio` | `number` | kg/kg | Humidity ratio, mass of water per mass of dry air |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - An input is outside its allowed range. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - The vapour pressure is not below `pressure`. The error kind is `inconsistent_inputs`. Pass inputs that agree with each other.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("hum_ratio_from_rel_hum", "si", { t_dry_bulb: 25, rel_hum: 0.5, pressure: 101325 });
console.log(result);
```

```text
{ hum_ratio: 0.009881043690749587 }
```

- **Method:** It finds the vapour pressure from the relative humidity, then converts it to a humidity ratio.

### `hum_ratio_from_specific_hum`

**In plain words:** Changes a specific humidity into a humidity ratio. Use it when your data counts water per kg of moist air.

- **Call:** `psy.call("hum_ratio_from_specific_hum", "si", inputs)` returns the result in f64. `psy.call32("hum_ratio_from_specific_hum", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `specific_hum` | `number` | kg/kg | specific humidity (kg of water per kg of moist air) | 0 or more and below 1 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `hum_ratio` | `number` | kg/kg | Humidity ratio, mass of water per mass of dry air |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `specific_hum` is below 0, or is 1 or above. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("hum_ratio_from_specific_hum", "si", { specific_hum: 0.01 });
console.log(result);
```

```text
{ hum_ratio: 0.010101010101010102 }
```

- **Method:** It divides the specific humidity by one minus the specific humidity.

### `hum_ratio_from_t_dew_point`

**In plain words:** Tells you the humidity ratio of the air when you know its dew point and the pressure. Use it when a dew-point sensor is your source.

- **Call:** `psy.call("hum_ratio_from_t_dew_point", "si", inputs)` returns the result in f64. `psy.call32("hum_ratio_from_t_dew_point", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dew_point` | `number` | degC | dew-point temperature (the temperature at which the air starts to drop water) | -100 to 200 |
| `pressure` | `number` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `hum_ratio` | `number` | kg/kg | Humidity ratio, mass of water per mass of dry air |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `t_dew_point` is outside -100 to 200 or `pressure` is 0 or below. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - The saturation pressure at the dew point is not below `pressure`. The error kind is `inconsistent_inputs`. Pass inputs that agree with each other.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("hum_ratio_from_t_dew_point", "si", { t_dew_point: 14, pressure: 101325 });
console.log(result);
```

```text
{ hum_ratio: 0.00997012812743079 }
```

- **Method:** It takes the saturation pressure at the dew point, then converts it to a humidity ratio.

### `hum_ratio_from_t_wet_bulb`

**In plain words:** Tells you the humidity ratio when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

- **Call:** `psy.call("hum_ratio_from_t_wet_bulb", "si", inputs)` returns the result in f64. `psy.call32("hum_ratio_from_t_wet_bulb", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `number` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200 |
| `t_wet_bulb` | `number` | degC | wet-bulb temperature (what a thermometer with a wet cloth on its tip shows) | -100 to 200, and not above the dry-bulb temperature |
| `pressure` | `number` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `hum_ratio` | `number` | kg/kg | Humidity ratio, mass of water per mass of dry air |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `t_wet_bulb` is outside -100 to 200, `pressure` is 0 or below, or an extreme `t_dry_bulb` makes the equation undefined. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - `t_wet_bulb` is above `t_dry_bulb`, or the saturation pressure at the wet bulb is not below `pressure`. The error kind is `inconsistent_inputs`. Pass inputs that agree with each other.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("hum_ratio_from_t_wet_bulb", "si", { t_dry_bulb: 25, t_wet_bulb: 18, pressure: 101325 });
console.log(result);
```

```text
{ hum_ratio: 0.010017730012246363 }
```

- **Method:** It applies the published wet-bulb equation to the saturated humidity ratio at the wet bulb.

### `hum_ratio_from_vap_pres`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the vapour pressure. Use it to move from a pressure view to a mass view.

- **Call:** `psy.call("hum_ratio_from_vap_pres", "si", inputs)` returns the result in f64. `psy.call32("hum_ratio_from_vap_pres", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vap_pres` | `number` | Pa | partial pressure of the water vapour in the air | 0 or more |
| `pressure` | `number` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `hum_ratio` | `number` | kg/kg | Humidity ratio, mass of water per mass of dry air |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `vap_pres` is negative, `pressure` is 0 or below, or the result overflows. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - `vap_pres` is not below `pressure`. The error kind is `inconsistent_inputs`. Pass inputs that agree with each other.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("hum_ratio_from_vap_pres", "si", { vap_pres: 1600, pressure: 101325 });
console.log(result);
```

```text
{ hum_ratio: 0.009978561042867887 }
```

- **Method:** It uses the ratio of the molar masses of water and dry air.

### `moist_air_density`

**In plain words:** Tells you the mass of 1 m3 of moist air, water included. Use it to turn an air flow in volume into a flow in mass.

- **Call:** `psy.call("moist_air_density", "si", inputs)` returns the result in f64. `psy.call32("moist_air_density", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `number` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200 |
| `hum_ratio` | `number` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | `number` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `moist_air_density` | `number` | kg/m3 | Density of moist air (mass of dry air plus water per volume) |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is at or below -273.15, or the result overflows. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("moist_air_density", "si", { t_dry_bulb: 25, hum_ratio: 0.01, pressure: 101325 });
console.log(result);
```

```text
{ moist_air_density: 1.1768752484970857 }
```

- **Method:** It divides the mass of dry air plus water by the volume of the moist air.

### `moist_air_enthalpy`

**In plain words:** Tells you the heat content of moist air, for each kg of dry air in it. Use it to size heating, cooling and drying.

- **Call:** `psy.call("moist_air_enthalpy", "si", inputs)` returns the result in f64. `psy.call32("moist_air_enthalpy", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `number` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200 |
| `hum_ratio` | `number` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `moist_air_enthalpy` | `number` | J/kg | Enthalpy of moist air per mass of dry air |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `hum_ratio` is negative or the result overflows. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("moist_air_enthalpy", "si", { t_dry_bulb: 25, hum_ratio: 0.01 });
console.log(result);
```

```text
{ moist_air_enthalpy: 50625 }
```

- **Method:** It adds the heat of the dry air and the heat of the water vapour.

### `moist_air_volume`

**In plain words:** Tells you how much space moist air takes, for each kg of dry air in it. Use it to size fans and ducts.

- **Call:** `psy.call("moist_air_volume", "si", inputs)` returns the result in f64. `psy.call32("moist_air_volume", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `number` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200 |
| `hum_ratio` | `number` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | `number` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `moist_air_volume` | `number` | m3/kg | Specific volume of moist air per mass of dry air |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is at or below absolute zero, or the result overflows. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("moist_air_volume", "si", { t_dry_bulb: 25, hum_ratio: 0.01, pressure: 101325 });
console.log(result);
```

```text
{ moist_air_volume: 0.8582048108240939 }
```

- **Method:** It applies the ideal gas law to the mix of dry air and water vapour.

### `rel_hum_from_hum_ratio`

**In plain words:** Tells you the relative humidity when you know how much water the air holds by mass. Use it to show a humidity that people know.

- **Call:** `psy.call("rel_hum_from_hum_ratio", "si", inputs)` returns the result in f64. `psy.call32("rel_hum_from_hum_ratio", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `number` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `hum_ratio` | `number` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | `number` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `rel_hum` | `number` | 1 | Relative humidity, fraction |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is outside -100 to 200, or the result overflows. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("rel_hum_from_hum_ratio", "si", { t_dry_bulb: 25, hum_ratio: 0.01, pressure: 101325 });
console.log(result);
```

```text
{ rel_hum: 0.5059241679834836 }
```

- **Method:** It converts the humidity ratio to a vapour pressure, then divides by the saturation pressure.

### `rel_hum_from_t_dew_point`

**In plain words:** Tells you the relative humidity when you know the air temperature and the dew point. Use it to turn a dew-point reading into a humidity that people know.

- **Call:** `psy.call("rel_hum_from_t_dew_point", "si", inputs)` returns the result in f64. `psy.call32("rel_hum_from_t_dew_point", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `number` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `t_dew_point` | `number` | degC | dew-point temperature (the temperature at which the air starts to drop water) | -100 to 200, and not above the dry-bulb temperature |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `rel_hum` | `number` | 1 | Relative humidity, fraction |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - A temperature is outside -100 to 200. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - `t_dew_point` is above `t_dry_bulb`. The error kind is `inconsistent_inputs`. Pass inputs that agree with each other.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("rel_hum_from_t_dew_point", "si", { t_dry_bulb: 25, t_dew_point: 14 });
console.log(result);
```

```text
{ rel_hum: 0.5044367223460126 }
```

- **Method:** It divides the saturation pressure at the dew point by the saturation pressure at the dry bulb.

### `rel_hum_from_t_wet_bulb`

**In plain words:** Tells you the relative humidity when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it with a wet-bulb thermometer.

- **Call:** `psy.call("rel_hum_from_t_wet_bulb", "si", inputs)` returns the result in f64. `psy.call32("rel_hum_from_t_wet_bulb", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `number` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `t_wet_bulb` | `number` | degC | wet-bulb temperature (what a thermometer with a wet cloth on its tip shows) | -100 to 200, and not above the dry-bulb temperature |
| `pressure` | `number` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `rel_hum` | `number` | 1 | Relative humidity, fraction |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - A temperature is outside -100 to 200 or `pressure` is 0 or below. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - `t_wet_bulb` is above `t_dry_bulb`, or the saturation pressure at the wet bulb is not below `pressure`. The error kind is `inconsistent_inputs`. Pass inputs that agree with each other.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("rel_hum_from_t_wet_bulb", "si", { t_dry_bulb: 25, t_wet_bulb: 18, pressure: 101325 });
console.log(result);
```

```text
{ rel_hum: 0.5068069530460323 }
```

- **Method:** It finds the humidity ratio from the wet bulb, then the relative humidity from that ratio.

### `rel_hum_from_vap_pres`

**In plain words:** Tells you how full of water the air is, as a fraction, when you know the vapour pressure. Use it to show a humidity that people know.

- **Call:** `psy.call("rel_hum_from_vap_pres", "si", inputs)` returns the result in f64. `psy.call32("rel_hum_from_vap_pres", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `number` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `vap_pres` | `number` | Pa | partial pressure of the water vapour in the air | 0 or more |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `rel_hum` | `number` | 1 | Relative humidity, fraction |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `vap_pres` is negative, `t_dry_bulb` is outside -100 to 200, or the result overflows. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("rel_hum_from_vap_pres", "si", { t_dry_bulb: 25, vap_pres: 1600 });
console.log(result);
```

```text
{ rel_hum: 0.5048566467684343 }
```

- **Method:** It divides the vapour pressure by the saturation pressure.

### `sat_air_enthalpy`

**In plain words:** Tells you the heat content of air that is full of water, at a given temperature and pressure. Use it for cooling-coil and drying work.

- **Call:** `psy.call("sat_air_enthalpy", "si", inputs)` returns the result in f64. `psy.call32("sat_air_enthalpy", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `number` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `pressure` | `number` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `sat_air_enthalpy` | `number` | J/kg | Enthalpy of saturated air per mass of dry air |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - An input is outside its allowed range. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - The saturation pressure is not below `pressure`. The error kind is `inconsistent_inputs`. Pass inputs that agree with each other.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("sat_air_enthalpy", "si", { t_dry_bulb: 25, pressure: 101325 });
console.log(result);
```

```text
{ sat_air_enthalpy: 76306.66020142043 }
```

- **Method:** It finds the saturated humidity ratio, then the moist-air enthalpy at that ratio.

### `sat_hum_ratio`

**In plain words:** Tells you the most water that air can carry, in kg per kg of dry air, at a given temperature and pressure. Use it to know when air is full.

- **Call:** `psy.call("sat_hum_ratio", "si", inputs)` returns the result in f64. `psy.call32("sat_hum_ratio", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `number` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `pressure` | `number` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `sat_hum_ratio` | `number` | kg/kg | Humidity ratio of saturated air |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - An input is outside its allowed range. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - The saturation pressure is not below `pressure`. The error kind is `inconsistent_inputs`. Pass inputs that agree with each other.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("sat_hum_ratio", "si", { t_dry_bulb: 25, pressure: 101325 });
console.log(result);
```

```text
{ sat_hum_ratio: 0.02008112274834953 }
```

- **Method:** It converts the saturation vapour pressure to a humidity ratio.

### `sat_vap_pres`

**In plain words:** Tells you the most water vapour that air can hold at a given temperature, written as a pressure. Use it as the base of most humidity work.

- **Call:** `psy.call("sat_vap_pres", "si", inputs)` returns the result in f64. `psy.call32("sat_vap_pres", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `number` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `sat_vap_pres` | `number` | Pa | Saturation vapour pressure |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `t_dry_bulb` is outside -100 to 200. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("sat_vap_pres", "si", { t_dry_bulb: 25 });
console.log(result);
```

```text
{ sat_vap_pres: 3169.2164701436163 }
```

- **Method:** It evaluates the published saturation-pressure formulas, one for ice and one for liquid water.

### `sea_level_pressure`

**In plain words:** Tells you what the pressure would be at sea level, when you know the pressure at your height. Use it to compare readings from places at different heights.

- **Call:** `psy.call("sea_level_pressure", "si", inputs)` returns the result in f64. `psy.call32("sea_level_pressure", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `station_pressure` | `number` | Pa | pressure that a barometer shows at the station | no limit in the code; the tests cover 30000 to 110000 |
| `altitude` | `number` | m | height above sea level | no limit in the code; the tests cover -500 to 10000 |
| `t_dry_bulb` | `number` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `sea_level_pressure` | `number` | Pa | Pressure reduced to sea level |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - The mean temperature of the air column, found from `t_dry_bulb` and `altitude`, is at or below absolute zero, or the result overflows. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("sea_level_pressure", "si", { station_pressure: 90000, altitude: 1000, t_dry_bulb: 25 });
console.log(result);
```

```text
{ sea_level_pressure: 100802.31394922058 }
```

- **Method:** It applies the hypsometric formula with the mean temperature of the air column.

### `specific_hum_from_hum_ratio`

**In plain words:** Changes a humidity ratio into a specific humidity. The first counts water per kg of dry air. The second counts water per kg of moist air.

- **Call:** `psy.call("specific_hum_from_hum_ratio", "si", inputs)` returns the result in f64. `psy.call32("specific_hum_from_hum_ratio", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hum_ratio` | `number` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `specific_hum` | `number` | kg/kg | Specific humidity, mass of water per mass of moist air |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `hum_ratio` is negative. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("specific_hum_from_hum_ratio", "si", { hum_ratio: 0.01 });
console.log(result);
```

```text
{ specific_hum: 0.009900990099009901 }
```

- **Method:** It divides the humidity ratio by one plus the humidity ratio.

### `standard_atm_pressure`

**In plain words:** Tells you the air pressure of a standard atmosphere at a height above sea level. Use it when you have no barometer reading.

- **Call:** `psy.call("standard_atm_pressure", "si", inputs)` returns the result in f64. `psy.call32("standard_atm_pressure", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | `number` | m | height above sea level | no limit in the code; the tests cover -500 to 10000 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `standard_atm_pressure` | `number` | Pa | Pressure of the standard atmosphere at the altitude |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `altitude` is so high that the base of the formula is negative, or the result overflows. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("standard_atm_pressure", "si", { altitude: 1000 });
console.log(result);
```

```text
{ standard_atm_pressure: 89874.51941577366 }
```

- **Method:** It applies the published standard-atmosphere formula for pressure.

### `standard_atm_temperature`

**In plain words:** Tells you the air temperature of a standard atmosphere at a height above sea level. Use it as a default when you have no measured temperature.

- **Call:** `psy.call("standard_atm_temperature", "si", inputs)` returns the result in f64. `psy.call32("standard_atm_temperature", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | `number` | m | height above sea level | no limit in the code; the tests cover -500 to 10000 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `standard_atm_temperature` | `number` | degC | Temperature of the standard atmosphere at the altitude |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("standard_atm_temperature", "si", { altitude: 1000 });
console.log(result);
```

```text
{ standard_atm_temperature: 8.5 }
```

- **Method:** It applies the published standard-atmosphere formula for temperature.

### `station_pressure`

**In plain words:** Tells you the pressure that a barometer shows at your height, when you know the sea-level pressure of a weather report. It is the reverse of `sea_level_pressure`.

- **Call:** `psy.call("station_pressure", "si", inputs)` returns the result in f64. `psy.call32("station_pressure", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sea_level_pressure` | `number` | Pa | pressure reduced to sea level | no limit in the code; the tests cover 30000 to 110000 |
| `altitude` | `number` | m | height above sea level | no limit in the code; the tests cover -500 to 10000 |
| `t_dry_bulb` | `number` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `station_pressure` | `number` | Pa | Observed pressure at the station altitude |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - The mean temperature of the air column, found from `t_dry_bulb` and `altitude`, is at or below absolute zero, or the result overflows. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("station_pressure", "si", { sea_level_pressure: 101325, altitude: 1000, t_dry_bulb: 25 });
console.log(result);
```

```text
{ station_pressure: 90466.67326103094 }
```

- **Method:** It applies the hypsometric formula with the mean temperature of the air column.

### `t_celsius_from_t_kelvin`

**In plain words:** Changes a temperature from kelvin to degrees Celsius. Use it to show an absolute temperature in a common scale.

- **Call:** `psy.call("t_celsius_from_t_kelvin", "si", inputs)` returns the result in f64. `psy.call32("t_celsius_from_t_kelvin", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI only.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_kelvin` | `number` | K | temperature in kelvin | no limit in the code; the tests cover 173.15 to 473.15 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `t_celsius` | `number` | degC | Temperature in degrees Celsius |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("t_celsius_from_t_kelvin", "si", { t_kelvin: 293.15 });
console.log(result);
```

```text
{ t_celsius: 20 }
```

- **Method:** It subtracts 273.15 from the input.

### `t_dew_point_from_hum_ratio`

**In plain words:** Tells you the dew point when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

- **Call:** `psy.call("t_dew_point_from_hum_ratio", "si", inputs)` returns the result in f64. `psy.call32("t_dew_point_from_hum_ratio", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `number` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `hum_ratio` | `number` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | `number` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `t_dew_point` | `number` | degC | Dew-point temperature |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is outside -100 to 200, or the vapour pressure has no dew point in -100 to 200. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. This is very rare. Change the inputs a little.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("t_dew_point_from_hum_ratio", "si", { t_dry_bulb: 25, hum_ratio: 0.01, pressure: 101325 });
console.log(result);
```

```text
{ t_dew_point: 14.04536872887272 }
```

- **Method:** It converts the humidity ratio to a vapour pressure, then searches by bisection for the dew point.

### `t_dew_point_from_rel_hum`

**In plain words:** Tells you the temperature at which the air starts to drop water, when you know the temperature and the relative humidity. Use it to check if a wall or a pipe will get wet.

- **Call:** `psy.call("t_dew_point_from_rel_hum", "si", inputs)` returns the result in f64. `psy.call32("t_dew_point_from_rel_hum", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `number` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `rel_hum` | `number` | 1 | relative humidity, as a fraction (0.5 means 50 %) | 0 to 1 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `t_dew_point` | `number` | degC | Dew-point temperature |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `t_dry_bulb` or `rel_hum` is outside its range, or `rel_hum` gives a vapour pressure below saturation at -100 degC. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. This is very rare. Change the inputs a little.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("t_dew_point_from_rel_hum", "si", { t_dry_bulb: 25, rel_hum: 0.5 });
console.log(result);
```

```text
{ t_dew_point: 13.86397326950961 }
```

- **Method:** It finds the vapour pressure, then searches by bisection for the temperature where that pressure is the saturation pressure.

### `t_dew_point_from_t_wet_bulb`

**In plain words:** Tells you the dew point when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

- **Call:** `psy.call("t_dew_point_from_t_wet_bulb", "si", inputs)` returns the result in f64. `psy.call32("t_dew_point_from_t_wet_bulb", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `number` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `t_wet_bulb` | `number` | degC | wet-bulb temperature (what a thermometer with a wet cloth on its tip shows) | -100 to 200, and not above the dry-bulb temperature |
| `pressure` | `number` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `t_dew_point` | `number` | degC | Dew-point temperature |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - A temperature that the calculation needs is outside -100 to 200 degC, or `pressure` is 0 or below. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - `t_wet_bulb` is above `t_dry_bulb`, or `pressure` is not above the saturation pressure that the calculation needs. The error kind is `inconsistent_inputs`. Pass inputs that agree with each other.
  - The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. This is very rare. Change the inputs a little.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("t_dew_point_from_t_wet_bulb", "si", { t_dry_bulb: 25, t_wet_bulb: 18, pressure: 101325 });
console.log(result);
```

```text
{ t_dew_point: 14.072239248051606 }
```

- **Method:** It finds the humidity ratio from the wet bulb, then the dew point from that ratio.

### `t_dew_point_from_vap_pres`

**In plain words:** Tells you the dew point when you know the vapour pressure. Use it when your data is a pressure of water vapour.

- **Call:** `psy.call("t_dew_point_from_vap_pres", "si", inputs)` returns the result in f64. `psy.call32("t_dew_point_from_vap_pres", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `number` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `vap_pres` | `number` | Pa | partial pressure of the water vapour in the air | 0.0014051 to 1555074 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `t_dew_point` | `number` | degC | Dew-point temperature |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `vap_pres` or `t_dry_bulb` is outside its range. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. This is very rare. Change the inputs a little.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("t_dew_point_from_vap_pres", "si", { t_dry_bulb: 25, vap_pres: 1600 });
console.log(result);
```

```text
{ t_dew_point: 14.0128200541009 }
```

- **Method:** It searches by bisection for the temperature where the saturation pressure equals the vapour pressure.

### `t_dry_bulb_from_enthalpy_and_hum_ratio`

**In plain words:** Tells you the air temperature when you know the heat content and the humidity ratio. Use it to undo a moist-air enthalpy calculation.

- **Call:** `psy.call("t_dry_bulb_from_enthalpy_and_hum_ratio", "si", inputs)` returns the result in f64. `psy.call32("t_dry_bulb_from_enthalpy_and_hum_ratio", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enthalpy` | `number` | J/kg | enthalpy of the moist air (heat content) per kg of dry air | no limit in the code; the tests cover -60000 to 2400000 |
| `hum_ratio` | `number` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `t_dry_bulb` | `number` | degC | Dry-bulb temperature |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `hum_ratio` is negative or the result is not finite. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("t_dry_bulb_from_enthalpy_and_hum_ratio", "si", { enthalpy: 50000, hum_ratio: 0.01 });
console.log(result);
```

```text
{ t_dry_bulb: 24.390005855943784 }
```

- **Method:** It solves the enthalpy equation for the temperature.

### `t_dry_bulb_from_moist_air_volume_and_hum_ratio`

**In plain words:** Tells you the air temperature when you know the volume of the air and the humidity ratio. Use it to undo a moist-air volume calculation.

- **Call:** `psy.call("t_dry_bulb_from_moist_air_volume_and_hum_ratio", "si", inputs)` returns the result in f64. `psy.call32("t_dry_bulb_from_moist_air_volume_and_hum_ratio", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | `number` | m3/kg | volume of the moist air per kg of dry air | no limit in the code; the tests cover 0.5 to 1.5 |
| `hum_ratio` | `number` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | `number` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `t_dry_bulb` | `number` | degC | Dry-bulb temperature |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `hum_ratio` is negative, `pressure` is 0 or below, or the result is not finite. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("t_dry_bulb_from_moist_air_volume_and_hum_ratio", "si", { volume: 0.86, hum_ratio: 0.01, pressure: 101325 });
console.log(result);
```

```text
{ t_dry_bulb: 25.62366890286063 }
```

- **Method:** It solves the ideal gas law for the temperature.

### `t_fahrenheit_from_t_rankine`

**In plain words:** Changes a temperature from degrees Rankine to degrees Fahrenheit. Use it to show an absolute IP temperature in a common scale.

- **Call:** `psy.call("t_fahrenheit_from_t_rankine", "ip", inputs)` returns the result in f64. `psy.call32("t_fahrenheit_from_t_rankine", "ip", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: IP only.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_rankine` | `number` | degR | temperature in degrees Rankine | no limit in the code; the tests cover 311.67 to 851.67 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `t_fahrenheit` | `number` | degF | Temperature in degrees Fahrenheit |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - The shift gives a result that is not finite. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("t_fahrenheit_from_t_rankine", "ip", { t_rankine: 530 });
console.log(result);
```

```text
{ t_fahrenheit: 70.32999999999998 }
```

- **Method:** It subtracts 459.67 from the input.

### `t_kelvin_from_t_celsius`

**In plain words:** Changes a temperature from degrees Celsius to kelvin. Use it when a formula needs absolute temperature.

- **Call:** `psy.call("t_kelvin_from_t_celsius", "si", inputs)` returns the result in f64. `psy.call32("t_kelvin_from_t_celsius", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI only.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_celsius` | `number` | degC | temperature in degrees Celsius | no limit in the code; the tests cover -100 to 200 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `t_kelvin` | `number` | K | Temperature in kelvin |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("t_kelvin_from_t_celsius", "si", { t_celsius: 20 });
console.log(result);
```

```text
{ t_kelvin: 293.15 }
```

- **Method:** It adds 273.15 to the input.

### `t_rankine_from_t_fahrenheit`

**In plain words:** Changes a temperature from degrees Fahrenheit to degrees Rankine. Use it for work in inch-pound (IP) units.

- **Call:** `psy.call("t_rankine_from_t_fahrenheit", "ip", inputs)` returns the result in f64. `psy.call32("t_rankine_from_t_fahrenheit", "ip", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: IP only.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_fahrenheit` | `number` | degF | temperature in degrees Fahrenheit | no limit in the code; the tests cover -148 to 392 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `t_rankine` | `number` | degR | Temperature in degrees Rankine |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - The shift gives a result that is not finite. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("t_rankine_from_t_fahrenheit", "ip", { t_fahrenheit: 68 });
console.log(result);
```

```text
{ t_rankine: 527.6700000000001 }
```

- **Method:** It adds 459.67 to the input.

### `t_wet_bulb_from_hum_ratio`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

- **Call:** `psy.call("t_wet_bulb_from_hum_ratio", "si", inputs)` returns the result in f64. `psy.call32("t_wet_bulb_from_hum_ratio", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `number` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `hum_ratio` | `number` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | `number` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `t_wet_bulb` | `number` | degC | Wet-bulb temperature |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `hum_ratio` is negative, `pressure` is 0 or below, a temperature that the solver needs is outside -100 to 200 degC, or the vapour pressure has no dew point in that range. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. This is very rare. Change the inputs a little.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("t_wet_bulb_from_hum_ratio", "si", { t_dry_bulb: 25, hum_ratio: 0.01, pressure: 101325 });
console.log(result);
```

```text
{ t_wet_bulb: 17.98567430224702 }
```

- **Method:** It searches by bisection for the wet bulb whose humidity ratio equals the input.

### `t_wet_bulb_from_rel_hum`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the temperature, the relative humidity and the pressure. Use it for cooling and heat-stress work.

- **Call:** `psy.call("t_wet_bulb_from_rel_hum", "si", inputs)` returns the result in f64. `psy.call32("t_wet_bulb_from_rel_hum", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `number` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `rel_hum` | `number` | 1 | relative humidity, as a fraction (0.5 means 50 %) | 0 to 1 |
| `pressure` | `number` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `t_wet_bulb` | `number` | degC | Wet-bulb temperature |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `t_dry_bulb` or `rel_hum` is outside its range, `pressure` is 0 or below, or the solver needs a temperature outside -100 to 200 degC. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - The vapour pressure is not below `pressure`. The error kind is `inconsistent_inputs`. Pass inputs that agree with each other.
  - The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. This is very rare. Change the inputs a little.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("t_wet_bulb_from_rel_hum", "si", { t_dry_bulb: 25, rel_hum: 0.5, pressure: 101325 });
console.log(result);
```

```text
{ t_wet_bulb: 17.889342251605253 }
```

- **Method:** It finds the humidity ratio, then searches by bisection for the wet bulb that gives that ratio.

### `t_wet_bulb_from_t_dew_point`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the dew point. Use it when a dew-point sensor is your source.

- **Call:** `psy.call("t_wet_bulb_from_t_dew_point", "si", inputs)` returns the result in f64. `psy.call32("t_wet_bulb_from_t_dew_point", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `number` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `t_dew_point` | `number` | degC | dew-point temperature (the temperature at which the air starts to drop water) | -100 to 200, and not above the dry-bulb temperature |
| `pressure` | `number` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `t_wet_bulb` | `number` | degC | Wet-bulb temperature |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - A temperature that the calculation needs is outside -100 to 200 degC, or `pressure` is 0 or below. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - `t_dew_point` is above `t_dry_bulb`, or `pressure` is not above the saturation pressure that the calculation needs. The error kind is `inconsistent_inputs`. Pass inputs that agree with each other.
  - The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. This is very rare. Change the inputs a little.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("t_wet_bulb_from_t_dew_point", "si", { t_dry_bulb: 25, t_dew_point: 14, pressure: 101325 });
console.log(result);
```

```text
{ t_wet_bulb: 17.961519194896454 }
```

- **Method:** It finds the humidity ratio from the dew point, then the wet bulb from that ratio.

### `vap_pres_from_hum_ratio`

**In plain words:** Tells you the vapour pressure of the air when you know the humidity ratio and the air pressure. Use it to move from a mass view to a pressure view of the water.

- **Call:** `psy.call("vap_pres_from_hum_ratio", "si", inputs)` returns the result in f64. `psy.call32("vap_pres_from_hum_ratio", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hum_ratio` | `number` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | `number` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `vap_pres` | `number` | Pa | Partial pressure of water vapour in moist air |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `hum_ratio` is negative or `pressure` is 0 or below. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("vap_pres_from_hum_ratio", "si", { hum_ratio: 0.01, pressure: 101325 });
console.log(result);
```

```text
{ vap_pres: 1603.383205816962 }
```

- **Method:** It splits the total pressure in proportion to the amounts of water and dry air.

### `vap_pres_from_rel_hum`

**In plain words:** Tells you how much water vapour the air holds, as a pressure, when you know the temperature and the relative humidity. Use it when a sensor gives relative humidity.

- **Call:** `psy.call("vap_pres_from_rel_hum", "si", inputs)` returns the result in f64. `psy.call32("vap_pres_from_rel_hum", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `number` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `rel_hum` | `number` | 1 | relative humidity, as a fraction (0.5 means 50 %) | 0 to 1 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `vap_pres` | `number` | Pa | Partial pressure of water vapour in moist air |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `t_dry_bulb` or `rel_hum` is outside its range. A common cause is 50 for 50 %. Pass 0.5.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("vap_pres_from_rel_hum", "si", { t_dry_bulb: 25, rel_hum: 0.5 });
console.log(result);
```

```text
{ vap_pres: 1584.6082350718082 }
```

- **Method:** It multiplies the saturation pressure by the relative humidity.

### `vap_pres_from_t_dew_point`

**In plain words:** Tells you how much water vapour the air holds when you know its dew point. Use it when a dew-point sensor is your source.

- **Call:** `psy.call("vap_pres_from_t_dew_point", "si", inputs)` returns the result in f64. `psy.call32("vap_pres_from_t_dew_point", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dew_point` | `number` | degC | dew-point temperature (the temperature at which the air starts to drop water) | -100 to 200 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `vap_pres` | `number` | Pa | Partial pressure of water vapour in moist air |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `t_dew_point` is outside -100 to 200. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("vap_pres_from_t_dew_point", "si", { t_dew_point: 14 });
console.log(result);
```

```text
{ vap_pres: 1598.6691686042452 }
```

- **Method:** It takes the saturation pressure at the dew point.

### `vapor_pressure_deficit`

**In plain words:** Tells you how much more water vapour the air could still take. Use it for plants, drying and other work where dryness of the air matters.

- **Call:** `psy.call("vapor_pressure_deficit", "si", inputs)` returns the result in f64. `psy.call32("vapor_pressure_deficit", "si", inputs)` takes the same arguments, works in single precision and rounds the result once to f32. Units: SI and IP. The second argument is "ip" for IP units.
- **Inputs:** an object. All values are JavaScript numbers (TypeScript type `Inputs`). Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `number` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `hum_ratio` | `number` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | `number` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** a frozen object (TypeScript type `Outputs`) with these keys.

| Key | Type | Unit | Meaning |
|---|---|---|---|
| `vapor_pressure_deficit` | `number` | Pa | Vapour pressure deficit |

- **Errors:** the call throws `PsychroError`. It throws `TypeError` for an unknown name, a missing input or a value that is not a number.
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `t_dry_bulb` is outside its range, `hum_ratio` is negative, or `pressure` is 0 or below. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const result = psy.call("vapor_pressure_deficit", "si", { t_dry_bulb: 25, hum_ratio: 0.01, pressure: 101325 });
console.log(result);
```

```text
{ vapor_pressure_deficit: 1565.8332643266544 }
```

- **Method:** It subtracts the actual vapour pressure from the saturation pressure.

### Whole columns with statistics

`psy.bulk("moist_air_enthalpy", "si", { t_dry_bulb: [20, 25], hum_ratio: [0.01, 0.01] },
{ summary: true, limits: [50000] })` gives named fields `code`, `values`, `status` and `stats`.
Six functions support columns in SI and IP: `moist_air_enthalpy`,
`t_dry_bulb_from_enthalpy_and_hum_ratio`, `moist_air_volume`, `moist_air_density`,
`dry_air_density` and `hum_ratio_from_vap_pres`. Existing single-value calls stay unchanged.
A failed row keeps its status code and is counted and left out of statistics.

Options select a summary, limits, a histogram and groups. Use `values: false` to omit both
output columns. Create `stats = psy.statistics(options)` for chunks; pass `{ stats, firstRow }`
to each call, then read `stats.result()`. Join two completed objects with `left.merge(right)`
in the same loaded module. Call `stats.close()` when done. Invalid options throw
`PsychroError` with code 11. The library computes all statistics and merges.
See the [bulk data guide](https://github.com/ricemath/ricemath-psychro/blob/main/docs/guide/bulk-data.md#javascript-wasm)
for named fields, limits, groups and worker use.

## Errors

A failed calculation throws `PsychroError`. It extends `Error`.
It has `code`, `kind`, `input`, `fn` and `variant`.

| Code | Kind | Cause |
|---|---|---|
| 1 | `out_of_range` | An input is outside its range. |
| 2 | `inconsistent_inputs` | The inputs do not agree with each other. |
| 3 | `no_convergence` | A search did not reach its aim. This is very rare. |
| 4 | `non_finite` | An input is NaN or infinite. |
| 100 | `unknown_function` | The function name is not known. |
| 101 | `unknown_variant` | The variant is not known. |

- For codes 1 to 4, `input` names the input that caused the error.
- For codes 100 and 101, `input` is an empty string.
- An unknown name or variant, a missing input or a value that is not a number throws `TypeError`.
- `CODE` maps the names `OK`, `OUT_OF_RANGE`, `INCONSISTENT_INPUTS`, `NO_CONVERGENCE`, `NON_FINITE`, `UNKNOWN_FUNCTION` and `UNKNOWN_VARIANT` to these numbers (`OK` is 0).

## Number types

- All values are JavaScript numbers. TypeScript types them as `number`.
- `call` computes in f64 (a 64-bit float, the JavaScript number).
- `call32` rounds each input as `Math.fround` rounds it, computes in f64 and rounds the result once to f32 (a 32-bit float). The result is still a JavaScript number.
- A value such as `0.1` is not the same number in f32 as in f64.
- One instance is for one thread and one call at a time.

### Forms `_f32` and `_ratio`

Each function has its plain form, which takes `number`. Two more forms add an ending to the name:
`name_f32` and `name_ratio`. They are members of the same tables (`psy.f64.si`, `psy.f64.ip`, `psy.comfort`,
`psy.process.si`, `psy.process.ip`), with the same input order.

**`_f32`.** The inputs are `number`. Each one is rounded to single precision (`Math.fround`), the function runs,
and the result is rounded one time to single precision. A value that does not fit in `f32` is a `PsychroError`.

```js
import { load } from "@ricemath/psychro";

const psy = await load();
console.log(psy.f64.si.sat_vap_pres(20));
console.log(psy.f64.si.sat_vap_pres_f32(20));
```

```text
2338.8037000739732
2338.8037109375
```

**`_ratio`.** Each real input is a `bigint` or `{ num, den }` with `bigint` parts, also mixed. The parts must be in
the range of a 64-bit integer. A denominator of 0 is a `PsychroError`. A whole number that `number` cannot hold
(for example 2^53 + 1) is a `PsychroError`, not a rounded value. A fraction is rounded one time to the nearest `number`.
The result is a `number`. Two functions have a formula of `+ - * /` only: `mix_fraction_for_humidity` and
`bypass_factor_of`. With them the result is exact, a reduced `{ num, den }` with `bigint` parts.

```js
import { load } from "@ricemath/psychro";

const psy = await load();
console.log(psy.f64.si.sat_vap_pres_ratio(20n));
console.log(psy.process.si.mix_fraction_for_humidity_ratio({ num: 10n, den: 1000n }, { num: 4n, den: 1000n }, { num: 8n, den: 1000n }));
```

```text
2338.8037000739732
{ num: 2n, den: 3n }
```

**Integers.** A `bigint` in a `_ratio` form is the integer form. A `number` that is a whole number is also
accepted by the plain form.

**No such form.** `air_state` takes an object and gives a record: it has no `_f32` and no `_ratio` form here,
because its call copies fields in and out by name. `heat_index_in_fitted_range` and `humidex_band` have no `_f32`
form: their result is a state or a class, not a real number. `bulk`, `statistics` and `uncertain` take lists or
numbers with a standard deviation and keep the plain form. A function with the form in the list but without it here
is named in this section.

## Accuracy

The library was compared with a calculation that uses 50 digits, on every test row of the 45 functions. It was also compared with PsychroLib, another library, and with table values.
In f64, every row is inside the limit of its function. The largest relative error against the 50-digit calculation is 5.19e-10. Two temperature conversions have results near 0, where a relative error has no meaning. For them the largest absolute error is 2.84e-14 degrees.
The WebAssembly build gives the same bits as the native Rust build on every test input, in f64 and in f32.
See also: the formulas are those of the ASHRAE Handbook, Fundamentals (2017), chapter 1, as cited by PsychroLib.
This is an alpha release. No standards body certifies or approves this library. It does not replace a check by a qualified person.

### Numbers with an uncertainty

Plain calls keep their signature, type, result bits and speed. Nothing more is required.
See [numbers with an uncertainty](https://github.com/ricemath/ricemath-psychro/blob/main/docs/guide/numbers-with-an-uncertainty.md) for measured inputs, warnings and unavailable outputs.

The inputs count as independent: `si.sat_vap_pres(25)` becomes
`si.sat_vap_pres({ value: 25, stdDev: 0.1 })`. Read `warnings` and `unavailable`.

## Release notes

### JavaScript package 0.1.0 - 2026-12-11
First release of `@ricemath/psychro` on npm.

- The functions run as WebAssembly, with f64 and f32 calls.
- The package has TypeScript types.
- Results are the same, bit for bit, as the Rust crate gives for the same inputs.

See the full list in [CHANGELOG.md](https://github.com/ricemath/ricemath-psychro/blob/main/CHANGELOG.d/_frame.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-psychro/issues).

## Technical notes

- Every number comes from the packaged `.wasm` file. The JavaScript wrapper computes nothing.
- The WebAssembly module is a thin layer over the Rust crate `ricemath-psychro`. It has no formula of its own.
- The package files are `psychro.js`, `psychro.d.ts`, `psychro.wasm` and the licence files. `wasm/build-npm.sh` builds them.
- The gate installs the package from an `npm pack` tarball, calls `load()` with no argument, and replays every fixture row. It checks the bits against the native build.
- More detail: [docs/wasm.md](https://github.com/ricemath/ricemath-psychro/blob/main/docs/wasm.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
