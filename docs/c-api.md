# ricemath-psychro, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-psychro/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-psychro/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-psychro/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-psychro/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-psychro/blob/main/docs/c-api.md) | [Ada](https://github.com/ricemath/ricemath-psychro/blob/main/docs/ada.md) | [Excel](https://github.com/ricemath/ricemath-psychro/blob/main/docs/excel.md) | [R](https://github.com/ricemath/ricemath-psychro/blob/main/r/README.md) | [COBOL](https://github.com/ricemath/ricemath-psychro/blob/main/cobol/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-psychro/blob/main/csharp/README.md) | [Perl](https://github.com/ricemath/ricemath-psychro/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-psychro/blob/main/java/README.md) | [Fortran](https://github.com/ricemath/ricemath-psychro/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-psychro/blob/main/docs/matlab.md) | [Kotlin](https://github.com/ricemath/ricemath-psychro/blob/main/kotlin/README.md) | [PHP](https://github.com/ricemath/ricemath-psychro/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-psychro/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-psychro/blob/main/vb/README.md)

Air always holds some water. `ricemath-psychro` is a library that does the sums about air and the water in it. These sums have the name psychrometrics. You give the library a few facts, such as the air temperature and the relative humidity. It gives you other facts, such as the temperature at which water starts to drop out of the air. People who design heating and cooling systems use it, and so do people who work on weather, greenhouses and drying rooms. For example, a room is at 25 degrees Celsius with 50 % relative humidity. Water starts to drop on any surface in that room that is colder than 13.9 degrees Celsius, so you know if a cold pipe will get wet.

The C library is `ricemath-psychro-capi` (folder `capi/`). It has every function in SI and IP units, in f64 and in f32. The header also works in C++ (C++11): it has `extern "C"`.

## Install

The library is in this repository only. It is in no package registry. Build it from a checkout.

- Needs: a Rust toolchain, version 1.85 or later, and a C compiler. It is built and tested on Linux.
- The library has no dependencies.

```sh
git clone https://github.com/ricemath/ricemath-psychro.git
cd ricemath-psychro
cargo build --release -p ricemath-psychro-capi
```

This writes the static library `target/release/libricemath_psychro_capi.a` and the shared library `target/release/libricemath_psychro_capi.so`.
The header is `capi/generated/ricemath_psychro.h`. The include line is `#include "ricemath_psychro.h"`.

Compile and link on Linux with the static library (the Rust standard library needs `-ldl -lpthread -lm`):

```sh
cc -std=c99 -I capi/generated prog.c target/release/libricemath_psychro_capi.a \
  -ldl -lpthread -lm -o prog
./prog
```

With the shared library:

```sh
cc -std=c99 -I capi/generated prog.c -L target/release -lricemath_psychro_capi -o prog
LD_LIBRARY_PATH=target/release ./prog
```

The shared library does not record the build folder. On Linux its SONAME is `libricemath_psychro_capi.so`, and on macOS its install name is `@rpath/libricemath_psychro_capi.dylib`, so a program finds it through the standard library folders or through an rpath set at link time, not through the build folder.

## Quick start

A complete program that gets a result:

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double w, t_wb, t_dp, p_w, h, v, mu;
    int32_t code = rm_psychro_calc_from_rel_hum_si(25.0, 0.5, 101325.0, &w, &t_wb, &t_dp, &p_w, &h, &v, &mu);
    if (code != 0) {
        return 1;
    }
    printf("humidity ratio %.6f kg/kg\n", w);
    printf("wet bulb %.3f degC\n", t_wb);
    printf("dew point %.3f degC\n", t_dp);
    return 0;
}
```

```text
humidity ratio 0.009881 kg/kg
wet bulb 17.889 degC
dew point 13.864 degC
```

A complete program that shows an error. The value 500 is outside -100 to 200:

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double p;
    int32_t code = rm_psychro_sat_vap_pres_si(500.0, &p);
    if (code != 0) {
        printf("code %d, kind %s, input %d\n", (int)code, rm_psychro_error_kind_name(code),
               (int)(code / 256) - 1);
    }
    return 0;
}
```

```text
code 257, kind out_of_range, input 0
```

The code is 1 + 256 * 1 = 257: kind 1 (`out_of_range`) and input 0 (the first input).

## Functions

### Batch values and statuses

Six functions have bulk forms: `moist_air_enthalpy`,
`t_dry_bulb_from_enthalpy_and_hum_ratio`, `moist_air_volume`, `moist_air_density`,
`dry_air_density` and `hum_ratio_from_vap_pres`.
Append `_batch` to a scalar C name, for example
`rm_psychro_moist_air_enthalpy_si_batch` or
`rm_psychro_moist_air_enthalpy_ip_f32_batch`.
Pass `size_t count`, a pointer to each input column in scalar order,
a pointer to the value column and an `int32_t *status` column.
Every column has `count` elements. Units and input limits are the scalar units
and limits listed below. Binary32 inputs widen to binary64; results round once.

Each good lane has status 0. Each failed lane has NaN and the scalar error code;
other lanes stay correct. The call returns 0 after writing all lanes, even when
some lanes fail. It returns 5 for a null pointer or 9 for an excessive count,
before writing. A zero count succeeds with null pointers.

Append `_batch_stats` (binary64 only) to give statistics of the results in the same pass:
`rm_psychro_moist_air_enthalpy_si_batch_stats(count, inputs..., out, status, first_row, stats)`.
`out` and `status` may be NULL. `stats` points to an `RmBatchStats` made by
`rm_psychro_stats_init(&s, sizeof s)`; NULL gives the plain call. Set `flags` (1 summary,
2 limits, 4 histogram, 8 groups). `rm_psychro_stats_merge` joins two structures (for example
one for each thread). A size that is not supported gives status 10 and no write; refused
options give 11. The statistics describe the results of the formula, not the uncertainty of the
inputs. A failed row is counted and left out. A percentile from a histogram is a range between
two bin edges.
For a nonzero count, all pointers must be aligned and valid for that count.
Output storage must be disjoint from inputs and from the other output.
Build the C crate with `--features simd` to select SIMD kernels where available.

```c
#include "ricemath_psychro.h"
#include <math.h>
#include <stdio.h>

int main(void)
{
    const double t[] = {20.0, NAN}, w[] = {0.01, 0.01};
    double out[2];
    int32_t status[2];
    if (rm_psychro_moist_air_enthalpy_si_batch(2, t, w, out, status) != 0) return 1;
    printf("%.2f %d\n", out[0], (int)status[0]);
    printf("%s %d\n", isnan(out[1]) ? "true" : "false", (int)status[1]);
    return 0;
}
```

```text
45502.00 0
true 260
```


Each function has up to four C names: `rm_psychro_<name>_<units>` (f64) and `rm_psychro_<name>_<units>_f32` (f32). `<name>` is the function name below. `<units>` is `si` or `ip`.
The inputs come first, in the order that the tables show. Then come one output pointer for each output, named `out_<output>`. Each function returns an `int32_t` code.
SI units are degrees Celsius, pascals, kilograms and metres. IP units are degrees Fahrenheit, pounds per square inch, pounds and feet. The tables show the SI units.
Four temperature-scale functions exist in one unit system only. A bundle (`calc_from_*`) has seven output pointers.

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
- **Moist-air state**: all the main properties of one sample of air. The library collects them with the bundle functions.
- **Error**: the answer of a function when it cannot give a result. It has a kind and the name of the bad input. No function stops the program.
- **NaN**: "not a number". It is a value that a computer gives for a sum that has no answer.
- **Bisection**: a search method. It halves an interval again and again until it finds the answer.

### `calc_from_rel_hum`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the relative humidity and the pressure. Use it when you need many properties at once.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_calc_from_rel_hum_si(double t_dry_bulb, double rel_hum, double pressure, double *out_hum_ratio, double *out_t_wet_bulb, double *out_t_dew_point, double *out_vap_pres, double *out_moist_air_enthalpy, double *out_moist_air_volume, double *out_degree_of_saturation);
int32_t rm_psychro_calc_from_rel_hum_ip(double t_dry_bulb, double rel_hum, double pressure, double *out_hum_ratio, double *out_t_wet_bulb, double *out_t_dew_point, double *out_vap_pres, double *out_moist_air_enthalpy, double *out_moist_air_volume, double *out_degree_of_saturation);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_calc_from_rel_hum_si_f32(float t_dry_bulb, float rel_hum, float pressure, float *out_hum_ratio, float *out_t_wet_bulb, float *out_t_dew_point, float *out_vap_pres, float *out_moist_air_enthalpy, float *out_moist_air_volume, float *out_degree_of_saturation);
int32_t rm_psychro_calc_from_rel_hum_ip_f32(float t_dry_bulb, float rel_hum, float pressure, float *out_hum_ratio, float *out_t_wet_bulb, float *out_t_dew_point, float *out_vap_pres, float *out_moist_air_enthalpy, float *out_moist_air_volume, float *out_degree_of_saturation);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `double` (`float` in f32) | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `rel_hum` | `double` (`float` in f32) | 1 | relative humidity, as a fraction (0.5 means 50 %) | 0 to 1 |
| `pressure` | `double` (`float` in f32) | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_hum_ratio` | `double *` (`float *` in f32) | kg/kg | Humidity ratio, mass of water per mass of dry air |
| `out_t_wet_bulb` | `double *` (`float *` in f32) | degC | Wet-bulb temperature |
| `out_t_dew_point` | `double *` (`float *` in f32) | degC | Dew-point temperature |
| `out_vap_pres` | `double *` (`float *` in f32) | Pa | Partial pressure of water vapour in moist air |
| `out_moist_air_enthalpy` | `double *` (`float *` in f32) | J/kg | Enthalpy of moist air per mass of dry air |
| `out_moist_air_volume` | `double *` (`float *` in f32) | m3/kg | Specific volume of moist air per mass of dry air |
| `out_degree_of_saturation` | `double *` (`float *` in f32) | 1 | Degree of saturation, humidity ratio over saturated humidity ratio |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - An input is outside its range, or the dew point of the state is below -100. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - The vapour pressure is not below `pressure`. The error kind is `inconsistent_inputs`. Pass inputs that agree with each other.
  - The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. This is very rare. Change the inputs a little.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double hum_ratio;
    double t_wet_bulb;
    double t_dew_point;
    double vap_pres;
    double moist_air_enthalpy;
    double moist_air_volume;
    double degree_of_saturation;
    int32_t code = rm_psychro_calc_from_rel_hum_si(25.0, 0.5, 101325.0, &hum_ratio, &t_wet_bulb, &t_dew_point, &vap_pres, &moist_air_enthalpy, &moist_air_volume, &degree_of_saturation);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("hum_ratio = %.9g\n", hum_ratio);
    printf("t_wet_bulb = %.9g\n", t_wet_bulb);
    printf("t_dew_point = %.9g\n", t_dew_point);
    printf("vap_pres = %.9g\n", vap_pres);
    printf("moist_air_enthalpy = %.9g\n", moist_air_enthalpy);
    printf("moist_air_volume = %.9g\n", moist_air_volume);
    printf("degree_of_saturation = %.9g\n", degree_of_saturation);
    return 0;
}
```

```text
hum_ratio = 0.00988104369
t_wet_bulb = 17.8893423
t_dew_point = 13.8639733
vap_pres = 1584.60824
moist_air_enthalpy = 50321.9588
moist_air_volume = 0.858043264
degree_of_saturation = 0.492056336
```

- **Method:** It calls the single functions in order and collects the results in one state.

### `calc_from_t_dew_point`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the dew point and the pressure. Use it when you need many properties at once.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_calc_from_t_dew_point_si(double t_dry_bulb, double t_dew_point, double pressure, double *out_hum_ratio, double *out_t_wet_bulb, double *out_rel_hum, double *out_vap_pres, double *out_moist_air_enthalpy, double *out_moist_air_volume, double *out_degree_of_saturation);
int32_t rm_psychro_calc_from_t_dew_point_ip(double t_dry_bulb, double t_dew_point, double pressure, double *out_hum_ratio, double *out_t_wet_bulb, double *out_rel_hum, double *out_vap_pres, double *out_moist_air_enthalpy, double *out_moist_air_volume, double *out_degree_of_saturation);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_calc_from_t_dew_point_si_f32(float t_dry_bulb, float t_dew_point, float pressure, float *out_hum_ratio, float *out_t_wet_bulb, float *out_rel_hum, float *out_vap_pres, float *out_moist_air_enthalpy, float *out_moist_air_volume, float *out_degree_of_saturation);
int32_t rm_psychro_calc_from_t_dew_point_ip_f32(float t_dry_bulb, float t_dew_point, float pressure, float *out_hum_ratio, float *out_t_wet_bulb, float *out_rel_hum, float *out_vap_pres, float *out_moist_air_enthalpy, float *out_moist_air_volume, float *out_degree_of_saturation);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `double` (`float` in f32) | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `t_dew_point` | `double` (`float` in f32) | degC | dew-point temperature (the temperature at which the air starts to drop water) | -100 to 200, and not above the dry-bulb temperature |
| `pressure` | `double` (`float` in f32) | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_hum_ratio` | `double *` (`float *` in f32) | kg/kg | Humidity ratio, mass of water per mass of dry air |
| `out_t_wet_bulb` | `double *` (`float *` in f32) | degC | Wet-bulb temperature |
| `out_rel_hum` | `double *` (`float *` in f32) | 1 | Relative humidity, fraction |
| `out_vap_pres` | `double *` (`float *` in f32) | Pa | Partial pressure of water vapour in moist air |
| `out_moist_air_enthalpy` | `double *` (`float *` in f32) | J/kg | Enthalpy of moist air per mass of dry air |
| `out_moist_air_volume` | `double *` (`float *` in f32) | m3/kg | Specific volume of moist air per mass of dry air |
| `out_degree_of_saturation` | `double *` (`float *` in f32) | 1 | Degree of saturation, humidity ratio over saturated humidity ratio |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - A temperature is outside -100 to 200, or `pressure` is 0 or below. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - `t_dew_point` is above `t_dry_bulb`, or the saturation pressure at the dew point is not below `pressure`. The error kind is `inconsistent_inputs`. Pass inputs that agree with each other.
  - The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. This is very rare. Change the inputs a little.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double hum_ratio;
    double t_wet_bulb;
    double rel_hum;
    double vap_pres;
    double moist_air_enthalpy;
    double moist_air_volume;
    double degree_of_saturation;
    int32_t code = rm_psychro_calc_from_t_dew_point_si(25.0, 14.0, 101325.0, &hum_ratio, &t_wet_bulb, &rel_hum, &vap_pres, &moist_air_enthalpy, &moist_air_volume, &degree_of_saturation);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("hum_ratio = %.9g\n", hum_ratio);
    printf("t_wet_bulb = %.9g\n", t_wet_bulb);
    printf("rel_hum = %.9g\n", rel_hum);
    printf("vap_pres = %.9g\n", vap_pres);
    printf("moist_air_enthalpy = %.9g\n", moist_air_enthalpy);
    printf("moist_air_volume = %.9g\n", moist_air_volume);
    printf("degree_of_saturation = %.9g\n", degree_of_saturation);
    return 0;
}
```

```text
hum_ratio = 0.00997012813
t_wet_bulb = 17.9615192
rel_hum = 0.504436722
vap_pres = 1598.66917
moist_air_enthalpy = 50548.9014
moist_air_volume = 0.858164244
degree_of_saturation = 0.496492564
```

- **Method:** It calls the single functions in order and collects the results in one state.

### `calc_from_t_wet_bulb`

**In plain words:** Gives you the whole moist-air state in one call, when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you need many properties at once.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_calc_from_t_wet_bulb_si(double t_dry_bulb, double t_wet_bulb, double pressure, double *out_hum_ratio, double *out_t_dew_point, double *out_rel_hum, double *out_vap_pres, double *out_moist_air_enthalpy, double *out_moist_air_volume, double *out_degree_of_saturation);
int32_t rm_psychro_calc_from_t_wet_bulb_ip(double t_dry_bulb, double t_wet_bulb, double pressure, double *out_hum_ratio, double *out_t_dew_point, double *out_rel_hum, double *out_vap_pres, double *out_moist_air_enthalpy, double *out_moist_air_volume, double *out_degree_of_saturation);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_calc_from_t_wet_bulb_si_f32(float t_dry_bulb, float t_wet_bulb, float pressure, float *out_hum_ratio, float *out_t_dew_point, float *out_rel_hum, float *out_vap_pres, float *out_moist_air_enthalpy, float *out_moist_air_volume, float *out_degree_of_saturation);
int32_t rm_psychro_calc_from_t_wet_bulb_ip_f32(float t_dry_bulb, float t_wet_bulb, float pressure, float *out_hum_ratio, float *out_t_dew_point, float *out_rel_hum, float *out_vap_pres, float *out_moist_air_enthalpy, float *out_moist_air_volume, float *out_degree_of_saturation);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `double` (`float` in f32) | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `t_wet_bulb` | `double` (`float` in f32) | degC | wet-bulb temperature (what a thermometer with a wet cloth on its tip shows) | -100 to 200, and not above the dry-bulb temperature |
| `pressure` | `double` (`float` in f32) | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_hum_ratio` | `double *` (`float *` in f32) | kg/kg | Humidity ratio, mass of water per mass of dry air |
| `out_t_dew_point` | `double *` (`float *` in f32) | degC | Dew-point temperature |
| `out_rel_hum` | `double *` (`float *` in f32) | 1 | Relative humidity, fraction |
| `out_vap_pres` | `double *` (`float *` in f32) | Pa | Partial pressure of water vapour in moist air |
| `out_moist_air_enthalpy` | `double *` (`float *` in f32) | J/kg | Enthalpy of moist air per mass of dry air |
| `out_moist_air_volume` | `double *` (`float *` in f32) | m3/kg | Specific volume of moist air per mass of dry air |
| `out_degree_of_saturation` | `double *` (`float *` in f32) | 1 | Degree of saturation, humidity ratio over saturated humidity ratio |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - A temperature is outside -100 to 200, `pressure` is 0 or below, or the dew point of the state is below -100. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - `t_wet_bulb` is above `t_dry_bulb`, or a saturation or vapour pressure is not below `pressure`. The error kind is `inconsistent_inputs`. Pass inputs that agree with each other.
  - The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. This is very rare. Change the inputs a little.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double hum_ratio;
    double t_dew_point;
    double rel_hum;
    double vap_pres;
    double moist_air_enthalpy;
    double moist_air_volume;
    double degree_of_saturation;
    int32_t code = rm_psychro_calc_from_t_wet_bulb_si(25.0, 18.0, 101325.0, &hum_ratio, &t_dew_point, &rel_hum, &vap_pres, &moist_air_enthalpy, &moist_air_volume, &degree_of_saturation);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("hum_ratio = %.9g\n", hum_ratio);
    printf("t_dew_point = %.9g\n", t_dew_point);
    printf("rel_hum = %.9g\n", rel_hum);
    printf("vap_pres = %.9g\n", vap_pres);
    printf("moist_air_enthalpy = %.9g\n", moist_air_enthalpy);
    printf("moist_air_volume = %.9g\n", moist_air_volume);
    printf("degree_of_saturation = %.9g\n", degree_of_saturation);
    return 0;
}
```

```text
hum_ratio = 0.01001773
t_dew_point = 14.0722392
rel_hum = 0.506806953
vap_pres = 1606.18094
moist_air_enthalpy = 50670.1672
moist_air_volume = 0.858228889
degree_of_saturation = 0.498863044
```

- **Method:** It calls the single functions in order and collects the results in one state.

### `degree_of_saturation`

**In plain words:** Tells you how full of water the air is, compared with full air at the same temperature and pressure. The answer is 0 for dry air and 1 for full air.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_degree_of_saturation_si(double t_dry_bulb, double hum_ratio, double pressure, double *out_degree_of_saturation);
int32_t rm_psychro_degree_of_saturation_ip(double t_dry_bulb, double hum_ratio, double pressure, double *out_degree_of_saturation);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_degree_of_saturation_si_f32(float t_dry_bulb, float hum_ratio, float pressure, float *out_degree_of_saturation);
int32_t rm_psychro_degree_of_saturation_ip_f32(float t_dry_bulb, float hum_ratio, float pressure, float *out_degree_of_saturation);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `double` (`float` in f32) | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `hum_ratio` | `double` (`float` in f32) | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | `double` (`float` in f32) | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_degree_of_saturation` | `double *` (`float *` in f32) | 1 | Degree of saturation, humidity ratio over saturated humidity ratio |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `t_dry_bulb` is outside -100 to 200, `hum_ratio` is negative, `pressure` is 0 or below, or the result overflows. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - The saturation pressure at `t_dry_bulb` is not below `pressure`. The error kind is `inconsistent_inputs`. Pass inputs that agree with each other.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double degree_of_saturation;
    int32_t code = rm_psychro_degree_of_saturation_si(25.0, 0.01, 101325.0, &degree_of_saturation);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("degree_of_saturation = %.9g\n", degree_of_saturation);
    return 0;
}
```

```text
degree_of_saturation = 0.497980124
```

- **Method:** It divides the humidity ratio by the saturated humidity ratio.

### `dry_air_density`

**In plain words:** Tells you the mass of 1 m3 of dry air, at a temperature and a pressure. Use it to turn an air flow in volume into a flow in mass.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_dry_air_density_si(double t_dry_bulb, double pressure, double *out_dry_air_density);
int32_t rm_psychro_dry_air_density_ip(double t_dry_bulb, double pressure, double *out_dry_air_density);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_dry_air_density_si_f32(float t_dry_bulb, float pressure, float *out_dry_air_density);
int32_t rm_psychro_dry_air_density_ip_f32(float t_dry_bulb, float pressure, float *out_dry_air_density);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `double` (`float` in f32) | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200 |
| `pressure` | `double` (`float` in f32) | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_dry_air_density` | `double *` (`float *` in f32) | kg/m3 | Density of dry air |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `pressure` is 0 or below, `t_dry_bulb` is at or below -273.15, or the result overflows. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double dry_air_density;
    int32_t code = rm_psychro_dry_air_density_si(25.0, 101325.0, &dry_air_density);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("dry_air_density = %.9g\n", dry_air_density);
    return 0;
}
```

```text
dry_air_density = 1.18395815
```

- **Method:** It applies the ideal gas law to dry air.

### `dry_air_enthalpy`

**In plain words:** Tells you the heat content of 1 kg of dry air at a temperature. Use it to size heating or cooling.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_dry_air_enthalpy_si(double t_dry_bulb, double *out_dry_air_enthalpy);
int32_t rm_psychro_dry_air_enthalpy_ip(double t_dry_bulb, double *out_dry_air_enthalpy);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_dry_air_enthalpy_si_f32(float t_dry_bulb, float *out_dry_air_enthalpy);
int32_t rm_psychro_dry_air_enthalpy_ip_f32(float t_dry_bulb, float *out_dry_air_enthalpy);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `double` (`float` in f32) | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_dry_air_enthalpy` | `double *` (`float *` in f32) | J/kg | Enthalpy of dry air |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - The result overflows. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double dry_air_enthalpy;
    int32_t code = rm_psychro_dry_air_enthalpy_si(25.0, &dry_air_enthalpy);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("dry_air_enthalpy = %.9g\n", dry_air_enthalpy);
    return 0;
}
```

```text
dry_air_enthalpy = 25150
```

- **Method:** It multiplies the specific heat of dry air by the temperature.

### `dry_air_volume`

**In plain words:** Tells you how much space 1 kg of dry air takes, at a temperature and a pressure. Use it to size fans and ducts.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_dry_air_volume_si(double t_dry_bulb, double pressure, double *out_dry_air_volume);
int32_t rm_psychro_dry_air_volume_ip(double t_dry_bulb, double pressure, double *out_dry_air_volume);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_dry_air_volume_si_f32(float t_dry_bulb, float pressure, float *out_dry_air_volume);
int32_t rm_psychro_dry_air_volume_ip_f32(float t_dry_bulb, float pressure, float *out_dry_air_volume);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `double` (`float` in f32) | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200 |
| `pressure` | `double` (`float` in f32) | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_dry_air_volume` | `double *` (`float *` in f32) | m3/kg | Specific volume of dry air |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `pressure` is 0 or below, `t_dry_bulb` is at or below -273.15, or the result overflows. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double dry_air_volume;
    int32_t code = rm_psychro_dry_air_volume_si(25.0, 101325.0, &dry_air_volume);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("dry_air_volume = %.9g\n", dry_air_volume);
    return 0;
}
```

```text
dry_air_volume = 0.844624449
```

- **Method:** It applies the ideal gas law to dry air.

### `hum_ratio_from_enthalpy_and_t_dry_bulb`

**In plain words:** Tells you the humidity ratio when you know the heat content and the air temperature. Use it to undo a moist-air enthalpy calculation.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si(double enthalpy, double t_dry_bulb, double *out_hum_ratio);
int32_t rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip(double enthalpy, double t_dry_bulb, double *out_hum_ratio);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si_f32(float enthalpy, float t_dry_bulb, float *out_hum_ratio);
int32_t rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32(float enthalpy, float t_dry_bulb, float *out_hum_ratio);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enthalpy` | `double` (`float` in f32) | J/kg | enthalpy of the moist air (heat content) per kg of dry air | no limit in the code; the tests cover -60000 to 2400000 |
| `t_dry_bulb` | `double` (`float` in f32) | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_hum_ratio` | `double *` (`float *` in f32) | kg/kg | Humidity ratio, mass of water per mass of dry air |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `t_dry_bulb` is so low (below about -1344) that the latent term is not positive, or the result overflows. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double hum_ratio;
    int32_t code = rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si(50000.0, 25.0, &hum_ratio);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("hum_ratio = %.9g\n", hum_ratio);
    return 0;
}
```

```text
hum_ratio = 0.00975466143
```

- **Method:** It solves the enthalpy equation for the humidity ratio.

### `hum_ratio_from_rel_hum`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the temperature, the relative humidity and the pressure. Use it when a sensor gives relative humidity.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_hum_ratio_from_rel_hum_si(double t_dry_bulb, double rel_hum, double pressure, double *out_hum_ratio);
int32_t rm_psychro_hum_ratio_from_rel_hum_ip(double t_dry_bulb, double rel_hum, double pressure, double *out_hum_ratio);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_hum_ratio_from_rel_hum_si_f32(float t_dry_bulb, float rel_hum, float pressure, float *out_hum_ratio);
int32_t rm_psychro_hum_ratio_from_rel_hum_ip_f32(float t_dry_bulb, float rel_hum, float pressure, float *out_hum_ratio);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `double` (`float` in f32) | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `rel_hum` | `double` (`float` in f32) | 1 | relative humidity, as a fraction (0.5 means 50 %) | 0 to 1 |
| `pressure` | `double` (`float` in f32) | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_hum_ratio` | `double *` (`float *` in f32) | kg/kg | Humidity ratio, mass of water per mass of dry air |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - An input is outside its allowed range. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - The vapour pressure is not below `pressure`. The error kind is `inconsistent_inputs`. Pass inputs that agree with each other.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double hum_ratio;
    int32_t code = rm_psychro_hum_ratio_from_rel_hum_si(25.0, 0.5, 101325.0, &hum_ratio);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("hum_ratio = %.9g\n", hum_ratio);
    return 0;
}
```

```text
hum_ratio = 0.00988104369
```

- **Method:** It finds the vapour pressure from the relative humidity, then converts it to a humidity ratio.

### `hum_ratio_from_specific_hum`

**In plain words:** Changes a specific humidity into a humidity ratio. Use it when your data counts water per kg of moist air.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_hum_ratio_from_specific_hum_si(double specific_hum, double *out_hum_ratio);
int32_t rm_psychro_hum_ratio_from_specific_hum_ip(double specific_hum, double *out_hum_ratio);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_hum_ratio_from_specific_hum_si_f32(float specific_hum, float *out_hum_ratio);
int32_t rm_psychro_hum_ratio_from_specific_hum_ip_f32(float specific_hum, float *out_hum_ratio);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `specific_hum` | `double` (`float` in f32) | kg/kg | specific humidity (kg of water per kg of moist air) | 0 or more and below 1 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_hum_ratio` | `double *` (`float *` in f32) | kg/kg | Humidity ratio, mass of water per mass of dry air |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `specific_hum` is below 0, or is 1 or above. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double hum_ratio;
    int32_t code = rm_psychro_hum_ratio_from_specific_hum_si(0.01, &hum_ratio);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("hum_ratio = %.9g\n", hum_ratio);
    return 0;
}
```

```text
hum_ratio = 0.0101010101
```

- **Method:** It divides the specific humidity by one minus the specific humidity.

### `hum_ratio_from_t_dew_point`

**In plain words:** Tells you the humidity ratio of the air when you know its dew point and the pressure. Use it when a dew-point sensor is your source.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_hum_ratio_from_t_dew_point_si(double t_dew_point, double pressure, double *out_hum_ratio);
int32_t rm_psychro_hum_ratio_from_t_dew_point_ip(double t_dew_point, double pressure, double *out_hum_ratio);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_hum_ratio_from_t_dew_point_si_f32(float t_dew_point, float pressure, float *out_hum_ratio);
int32_t rm_psychro_hum_ratio_from_t_dew_point_ip_f32(float t_dew_point, float pressure, float *out_hum_ratio);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dew_point` | `double` (`float` in f32) | degC | dew-point temperature (the temperature at which the air starts to drop water) | -100 to 200 |
| `pressure` | `double` (`float` in f32) | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_hum_ratio` | `double *` (`float *` in f32) | kg/kg | Humidity ratio, mass of water per mass of dry air |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `t_dew_point` is outside -100 to 200 or `pressure` is 0 or below. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - The saturation pressure at the dew point is not below `pressure`. The error kind is `inconsistent_inputs`. Pass inputs that agree with each other.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double hum_ratio;
    int32_t code = rm_psychro_hum_ratio_from_t_dew_point_si(14.0, 101325.0, &hum_ratio);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("hum_ratio = %.9g\n", hum_ratio);
    return 0;
}
```

```text
hum_ratio = 0.00997012813
```

- **Method:** It takes the saturation pressure at the dew point, then converts it to a humidity ratio.

### `hum_ratio_from_t_wet_bulb`

**In plain words:** Tells you the humidity ratio when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_hum_ratio_from_t_wet_bulb_si(double t_dry_bulb, double t_wet_bulb, double pressure, double *out_hum_ratio);
int32_t rm_psychro_hum_ratio_from_t_wet_bulb_ip(double t_dry_bulb, double t_wet_bulb, double pressure, double *out_hum_ratio);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_hum_ratio_from_t_wet_bulb_si_f32(float t_dry_bulb, float t_wet_bulb, float pressure, float *out_hum_ratio);
int32_t rm_psychro_hum_ratio_from_t_wet_bulb_ip_f32(float t_dry_bulb, float t_wet_bulb, float pressure, float *out_hum_ratio);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `double` (`float` in f32) | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200 |
| `t_wet_bulb` | `double` (`float` in f32) | degC | wet-bulb temperature (what a thermometer with a wet cloth on its tip shows) | -100 to 200, and not above the dry-bulb temperature |
| `pressure` | `double` (`float` in f32) | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_hum_ratio` | `double *` (`float *` in f32) | kg/kg | Humidity ratio, mass of water per mass of dry air |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `t_wet_bulb` is outside -100 to 200, `pressure` is 0 or below, or an extreme `t_dry_bulb` makes the equation undefined. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - `t_wet_bulb` is above `t_dry_bulb`, or the saturation pressure at the wet bulb is not below `pressure`. The error kind is `inconsistent_inputs`. Pass inputs that agree with each other.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double hum_ratio;
    int32_t code = rm_psychro_hum_ratio_from_t_wet_bulb_si(25.0, 18.0, 101325.0, &hum_ratio);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("hum_ratio = %.9g\n", hum_ratio);
    return 0;
}
```

```text
hum_ratio = 0.01001773
```

- **Method:** It applies the published wet-bulb equation to the saturated humidity ratio at the wet bulb.

### `hum_ratio_from_vap_pres`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the vapour pressure. Use it to move from a pressure view to a mass view.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_hum_ratio_from_vap_pres_si(double vap_pres, double pressure, double *out_hum_ratio);
int32_t rm_psychro_hum_ratio_from_vap_pres_ip(double vap_pres, double pressure, double *out_hum_ratio);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_hum_ratio_from_vap_pres_si_f32(float vap_pres, float pressure, float *out_hum_ratio);
int32_t rm_psychro_hum_ratio_from_vap_pres_ip_f32(float vap_pres, float pressure, float *out_hum_ratio);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vap_pres` | `double` (`float` in f32) | Pa | partial pressure of the water vapour in the air | 0 or more |
| `pressure` | `double` (`float` in f32) | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_hum_ratio` | `double *` (`float *` in f32) | kg/kg | Humidity ratio, mass of water per mass of dry air |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `vap_pres` is negative, `pressure` is 0 or below, or the result overflows. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - `vap_pres` is not below `pressure`. The error kind is `inconsistent_inputs`. Pass inputs that agree with each other.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double hum_ratio;
    int32_t code = rm_psychro_hum_ratio_from_vap_pres_si(1600.0, 101325.0, &hum_ratio);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("hum_ratio = %.9g\n", hum_ratio);
    return 0;
}
```

```text
hum_ratio = 0.00997856104
```

- **Method:** It uses the ratio of the molar masses of water and dry air.

### `moist_air_density`

**In plain words:** Tells you the mass of 1 m3 of moist air, water included. Use it to turn an air flow in volume into a flow in mass.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_moist_air_density_si(double t_dry_bulb, double hum_ratio, double pressure, double *out_moist_air_density);
int32_t rm_psychro_moist_air_density_ip(double t_dry_bulb, double hum_ratio, double pressure, double *out_moist_air_density);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_moist_air_density_si_f32(float t_dry_bulb, float hum_ratio, float pressure, float *out_moist_air_density);
int32_t rm_psychro_moist_air_density_ip_f32(float t_dry_bulb, float hum_ratio, float pressure, float *out_moist_air_density);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `double` (`float` in f32) | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200 |
| `hum_ratio` | `double` (`float` in f32) | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | `double` (`float` in f32) | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_moist_air_density` | `double *` (`float *` in f32) | kg/m3 | Density of moist air (mass of dry air plus water per volume) |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is at or below -273.15, or the result overflows. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double moist_air_density;
    int32_t code = rm_psychro_moist_air_density_si(25.0, 0.01, 101325.0, &moist_air_density);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("moist_air_density = %.9g\n", moist_air_density);
    return 0;
}
```

```text
moist_air_density = 1.17687525
```

- **Method:** It divides the mass of dry air plus water by the volume of the moist air.

### `moist_air_enthalpy`

**In plain words:** Tells you the heat content of moist air, for each kg of dry air in it. Use it to size heating, cooling and drying.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_moist_air_enthalpy_si(double t_dry_bulb, double hum_ratio, double *out_moist_air_enthalpy);
int32_t rm_psychro_moist_air_enthalpy_ip(double t_dry_bulb, double hum_ratio, double *out_moist_air_enthalpy);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_moist_air_enthalpy_si_f32(float t_dry_bulb, float hum_ratio, float *out_moist_air_enthalpy);
int32_t rm_psychro_moist_air_enthalpy_ip_f32(float t_dry_bulb, float hum_ratio, float *out_moist_air_enthalpy);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `double` (`float` in f32) | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200 |
| `hum_ratio` | `double` (`float` in f32) | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_moist_air_enthalpy` | `double *` (`float *` in f32) | J/kg | Enthalpy of moist air per mass of dry air |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `hum_ratio` is negative or the result overflows. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double moist_air_enthalpy;
    int32_t code = rm_psychro_moist_air_enthalpy_si(25.0, 0.01, &moist_air_enthalpy);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("moist_air_enthalpy = %.9g\n", moist_air_enthalpy);
    return 0;
}
```

```text
moist_air_enthalpy = 50625
```

- **Method:** It adds the heat of the dry air and the heat of the water vapour.

### `moist_air_volume`

**In plain words:** Tells you how much space moist air takes, for each kg of dry air in it. Use it to size fans and ducts.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_moist_air_volume_si(double t_dry_bulb, double hum_ratio, double pressure, double *out_moist_air_volume);
int32_t rm_psychro_moist_air_volume_ip(double t_dry_bulb, double hum_ratio, double pressure, double *out_moist_air_volume);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_moist_air_volume_si_f32(float t_dry_bulb, float hum_ratio, float pressure, float *out_moist_air_volume);
int32_t rm_psychro_moist_air_volume_ip_f32(float t_dry_bulb, float hum_ratio, float pressure, float *out_moist_air_volume);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `double` (`float` in f32) | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200 |
| `hum_ratio` | `double` (`float` in f32) | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | `double` (`float` in f32) | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_moist_air_volume` | `double *` (`float *` in f32) | m3/kg | Specific volume of moist air per mass of dry air |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is at or below absolute zero, or the result overflows. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double moist_air_volume;
    int32_t code = rm_psychro_moist_air_volume_si(25.0, 0.01, 101325.0, &moist_air_volume);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("moist_air_volume = %.9g\n", moist_air_volume);
    return 0;
}
```

```text
moist_air_volume = 0.858204811
```

- **Method:** It applies the ideal gas law to the mix of dry air and water vapour.

### `rel_hum_from_hum_ratio`

**In plain words:** Tells you the relative humidity when you know how much water the air holds by mass. Use it to show a humidity that people know.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_rel_hum_from_hum_ratio_si(double t_dry_bulb, double hum_ratio, double pressure, double *out_rel_hum);
int32_t rm_psychro_rel_hum_from_hum_ratio_ip(double t_dry_bulb, double hum_ratio, double pressure, double *out_rel_hum);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_rel_hum_from_hum_ratio_si_f32(float t_dry_bulb, float hum_ratio, float pressure, float *out_rel_hum);
int32_t rm_psychro_rel_hum_from_hum_ratio_ip_f32(float t_dry_bulb, float hum_ratio, float pressure, float *out_rel_hum);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `double` (`float` in f32) | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `hum_ratio` | `double` (`float` in f32) | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | `double` (`float` in f32) | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_rel_hum` | `double *` (`float *` in f32) | 1 | Relative humidity, fraction |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is outside -100 to 200, or the result overflows. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double rel_hum;
    int32_t code = rm_psychro_rel_hum_from_hum_ratio_si(25.0, 0.01, 101325.0, &rel_hum);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("rel_hum = %.9g\n", rel_hum);
    return 0;
}
```

```text
rel_hum = 0.505924168
```

- **Method:** It converts the humidity ratio to a vapour pressure, then divides by the saturation pressure.

### `rel_hum_from_t_dew_point`

**In plain words:** Tells you the relative humidity when you know the air temperature and the dew point. Use it to turn a dew-point reading into a humidity that people know.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_rel_hum_from_t_dew_point_si(double t_dry_bulb, double t_dew_point, double *out_rel_hum);
int32_t rm_psychro_rel_hum_from_t_dew_point_ip(double t_dry_bulb, double t_dew_point, double *out_rel_hum);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_rel_hum_from_t_dew_point_si_f32(float t_dry_bulb, float t_dew_point, float *out_rel_hum);
int32_t rm_psychro_rel_hum_from_t_dew_point_ip_f32(float t_dry_bulb, float t_dew_point, float *out_rel_hum);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `double` (`float` in f32) | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `t_dew_point` | `double` (`float` in f32) | degC | dew-point temperature (the temperature at which the air starts to drop water) | -100 to 200, and not above the dry-bulb temperature |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_rel_hum` | `double *` (`float *` in f32) | 1 | Relative humidity, fraction |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - A temperature is outside -100 to 200. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - `t_dew_point` is above `t_dry_bulb`. The error kind is `inconsistent_inputs`. Pass inputs that agree with each other.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double rel_hum;
    int32_t code = rm_psychro_rel_hum_from_t_dew_point_si(25.0, 14.0, &rel_hum);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("rel_hum = %.9g\n", rel_hum);
    return 0;
}
```

```text
rel_hum = 0.504436722
```

- **Method:** It divides the saturation pressure at the dew point by the saturation pressure at the dry bulb.

### `rel_hum_from_t_wet_bulb`

**In plain words:** Tells you the relative humidity when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it with a wet-bulb thermometer.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_rel_hum_from_t_wet_bulb_si(double t_dry_bulb, double t_wet_bulb, double pressure, double *out_rel_hum);
int32_t rm_psychro_rel_hum_from_t_wet_bulb_ip(double t_dry_bulb, double t_wet_bulb, double pressure, double *out_rel_hum);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_rel_hum_from_t_wet_bulb_si_f32(float t_dry_bulb, float t_wet_bulb, float pressure, float *out_rel_hum);
int32_t rm_psychro_rel_hum_from_t_wet_bulb_ip_f32(float t_dry_bulb, float t_wet_bulb, float pressure, float *out_rel_hum);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `double` (`float` in f32) | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `t_wet_bulb` | `double` (`float` in f32) | degC | wet-bulb temperature (what a thermometer with a wet cloth on its tip shows) | -100 to 200, and not above the dry-bulb temperature |
| `pressure` | `double` (`float` in f32) | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_rel_hum` | `double *` (`float *` in f32) | 1 | Relative humidity, fraction |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - A temperature is outside -100 to 200 or `pressure` is 0 or below. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - `t_wet_bulb` is above `t_dry_bulb`, or the saturation pressure at the wet bulb is not below `pressure`. The error kind is `inconsistent_inputs`. Pass inputs that agree with each other.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double rel_hum;
    int32_t code = rm_psychro_rel_hum_from_t_wet_bulb_si(25.0, 18.0, 101325.0, &rel_hum);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("rel_hum = %.9g\n", rel_hum);
    return 0;
}
```

```text
rel_hum = 0.506806953
```

- **Method:** It finds the humidity ratio from the wet bulb, then the relative humidity from that ratio.

### `rel_hum_from_vap_pres`

**In plain words:** Tells you how full of water the air is, as a fraction, when you know the vapour pressure. Use it to show a humidity that people know.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_rel_hum_from_vap_pres_si(double t_dry_bulb, double vap_pres, double *out_rel_hum);
int32_t rm_psychro_rel_hum_from_vap_pres_ip(double t_dry_bulb, double vap_pres, double *out_rel_hum);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_rel_hum_from_vap_pres_si_f32(float t_dry_bulb, float vap_pres, float *out_rel_hum);
int32_t rm_psychro_rel_hum_from_vap_pres_ip_f32(float t_dry_bulb, float vap_pres, float *out_rel_hum);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `double` (`float` in f32) | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `vap_pres` | `double` (`float` in f32) | Pa | partial pressure of the water vapour in the air | 0 or more |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_rel_hum` | `double *` (`float *` in f32) | 1 | Relative humidity, fraction |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `vap_pres` is negative, `t_dry_bulb` is outside -100 to 200, or the result overflows. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double rel_hum;
    int32_t code = rm_psychro_rel_hum_from_vap_pres_si(25.0, 1600.0, &rel_hum);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("rel_hum = %.9g\n", rel_hum);
    return 0;
}
```

```text
rel_hum = 0.504856647
```

- **Method:** It divides the vapour pressure by the saturation pressure.

### `sat_air_enthalpy`

**In plain words:** Tells you the heat content of air that is full of water, at a given temperature and pressure. Use it for cooling-coil and drying work.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_sat_air_enthalpy_si(double t_dry_bulb, double pressure, double *out_sat_air_enthalpy);
int32_t rm_psychro_sat_air_enthalpy_ip(double t_dry_bulb, double pressure, double *out_sat_air_enthalpy);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_sat_air_enthalpy_si_f32(float t_dry_bulb, float pressure, float *out_sat_air_enthalpy);
int32_t rm_psychro_sat_air_enthalpy_ip_f32(float t_dry_bulb, float pressure, float *out_sat_air_enthalpy);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `double` (`float` in f32) | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `pressure` | `double` (`float` in f32) | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_sat_air_enthalpy` | `double *` (`float *` in f32) | J/kg | Enthalpy of saturated air per mass of dry air |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - An input is outside its allowed range. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - The saturation pressure is not below `pressure`. The error kind is `inconsistent_inputs`. Pass inputs that agree with each other.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double sat_air_enthalpy;
    int32_t code = rm_psychro_sat_air_enthalpy_si(25.0, 101325.0, &sat_air_enthalpy);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("sat_air_enthalpy = %.9g\n", sat_air_enthalpy);
    return 0;
}
```

```text
sat_air_enthalpy = 76306.6602
```

- **Method:** It finds the saturated humidity ratio, then the moist-air enthalpy at that ratio.

### `sat_hum_ratio`

**In plain words:** Tells you the most water that air can carry, in kg per kg of dry air, at a given temperature and pressure. Use it to know when air is full.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_sat_hum_ratio_si(double t_dry_bulb, double pressure, double *out_sat_hum_ratio);
int32_t rm_psychro_sat_hum_ratio_ip(double t_dry_bulb, double pressure, double *out_sat_hum_ratio);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_sat_hum_ratio_si_f32(float t_dry_bulb, float pressure, float *out_sat_hum_ratio);
int32_t rm_psychro_sat_hum_ratio_ip_f32(float t_dry_bulb, float pressure, float *out_sat_hum_ratio);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `double` (`float` in f32) | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `pressure` | `double` (`float` in f32) | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_sat_hum_ratio` | `double *` (`float *` in f32) | kg/kg | Humidity ratio of saturated air |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - An input is outside its allowed range. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - The saturation pressure is not below `pressure`. The error kind is `inconsistent_inputs`. Pass inputs that agree with each other.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double sat_hum_ratio;
    int32_t code = rm_psychro_sat_hum_ratio_si(25.0, 101325.0, &sat_hum_ratio);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("sat_hum_ratio = %.9g\n", sat_hum_ratio);
    return 0;
}
```

```text
sat_hum_ratio = 0.0200811227
```

- **Method:** It converts the saturation vapour pressure to a humidity ratio.

### `sat_vap_pres`

**In plain words:** Tells you the most water vapour that air can hold at a given temperature, written as a pressure. Use it as the base of most humidity work.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_sat_vap_pres_si(double t_dry_bulb, double *out_sat_vap_pres);
int32_t rm_psychro_sat_vap_pres_ip(double t_dry_bulb, double *out_sat_vap_pres);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_sat_vap_pres_si_f32(float t_dry_bulb, float *out_sat_vap_pres);
int32_t rm_psychro_sat_vap_pres_ip_f32(float t_dry_bulb, float *out_sat_vap_pres);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `double` (`float` in f32) | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_sat_vap_pres` | `double *` (`float *` in f32) | Pa | Saturation vapour pressure |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `t_dry_bulb` is outside -100 to 200. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double sat_vap_pres;
    int32_t code = rm_psychro_sat_vap_pres_si(25.0, &sat_vap_pres);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("sat_vap_pres = %.9g\n", sat_vap_pres);
    return 0;
}
```

```text
sat_vap_pres = 3169.21647
```

- **Method:** It evaluates the published saturation-pressure formulas, one for ice and one for liquid water.

### `sea_level_pressure`

**In plain words:** Tells you what the pressure would be at sea level, when you know the pressure at your height. Use it to compare readings from places at different heights.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_sea_level_pressure_si(double station_pressure, double altitude, double t_dry_bulb, double *out_sea_level_pressure);
int32_t rm_psychro_sea_level_pressure_ip(double station_pressure, double altitude, double t_dry_bulb, double *out_sea_level_pressure);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_sea_level_pressure_si_f32(float station_pressure, float altitude, float t_dry_bulb, float *out_sea_level_pressure);
int32_t rm_psychro_sea_level_pressure_ip_f32(float station_pressure, float altitude, float t_dry_bulb, float *out_sea_level_pressure);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `station_pressure` | `double` (`float` in f32) | Pa | pressure that a barometer shows at the station | no limit in the code; the tests cover 30000 to 110000 |
| `altitude` | `double` (`float` in f32) | m | height above sea level | no limit in the code; the tests cover -500 to 10000 |
| `t_dry_bulb` | `double` (`float` in f32) | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_sea_level_pressure` | `double *` (`float *` in f32) | Pa | Pressure reduced to sea level |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - The mean temperature of the air column, found from `t_dry_bulb` and `altitude`, is at or below absolute zero, or the result overflows. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double sea_level_pressure;
    int32_t code = rm_psychro_sea_level_pressure_si(90000.0, 1000.0, 25.0, &sea_level_pressure);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("sea_level_pressure = %.9g\n", sea_level_pressure);
    return 0;
}
```

```text
sea_level_pressure = 100802.314
```

- **Method:** It applies the hypsometric formula with the mean temperature of the air column.

### `specific_hum_from_hum_ratio`

**In plain words:** Changes a humidity ratio into a specific humidity. The first counts water per kg of dry air. The second counts water per kg of moist air.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_specific_hum_from_hum_ratio_si(double hum_ratio, double *out_specific_hum);
int32_t rm_psychro_specific_hum_from_hum_ratio_ip(double hum_ratio, double *out_specific_hum);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_specific_hum_from_hum_ratio_si_f32(float hum_ratio, float *out_specific_hum);
int32_t rm_psychro_specific_hum_from_hum_ratio_ip_f32(float hum_ratio, float *out_specific_hum);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hum_ratio` | `double` (`float` in f32) | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_specific_hum` | `double *` (`float *` in f32) | kg/kg | Specific humidity, mass of water per mass of moist air |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `hum_ratio` is negative. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double specific_hum;
    int32_t code = rm_psychro_specific_hum_from_hum_ratio_si(0.01, &specific_hum);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("specific_hum = %.9g\n", specific_hum);
    return 0;
}
```

```text
specific_hum = 0.0099009901
```

- **Method:** It divides the humidity ratio by one plus the humidity ratio.

### `standard_atm_pressure`

**In plain words:** Tells you the air pressure of a standard atmosphere at a height above sea level. Use it when you have no barometer reading.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_standard_atm_pressure_si(double altitude, double *out_standard_atm_pressure);
int32_t rm_psychro_standard_atm_pressure_ip(double altitude, double *out_standard_atm_pressure);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_standard_atm_pressure_si_f32(float altitude, float *out_standard_atm_pressure);
int32_t rm_psychro_standard_atm_pressure_ip_f32(float altitude, float *out_standard_atm_pressure);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | `double` (`float` in f32) | m | height above sea level | no limit in the code; the tests cover -500 to 10000 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_standard_atm_pressure` | `double *` (`float *` in f32) | Pa | Pressure of the standard atmosphere at the altitude |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `altitude` is so high that the base of the formula is negative, or the result overflows. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double standard_atm_pressure;
    int32_t code = rm_psychro_standard_atm_pressure_si(1000.0, &standard_atm_pressure);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("standard_atm_pressure = %.9g\n", standard_atm_pressure);
    return 0;
}
```

```text
standard_atm_pressure = 89874.5194
```

- **Method:** It applies the published standard-atmosphere formula for pressure.

### `standard_atm_temperature`

**In plain words:** Tells you the air temperature of a standard atmosphere at a height above sea level. Use it as a default when you have no measured temperature.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_standard_atm_temperature_si(double altitude, double *out_standard_atm_temperature);
int32_t rm_psychro_standard_atm_temperature_ip(double altitude, double *out_standard_atm_temperature);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_standard_atm_temperature_si_f32(float altitude, float *out_standard_atm_temperature);
int32_t rm_psychro_standard_atm_temperature_ip_f32(float altitude, float *out_standard_atm_temperature);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | `double` (`float` in f32) | m | height above sea level | no limit in the code; the tests cover -500 to 10000 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_standard_atm_temperature` | `double *` (`float *` in f32) | degC | Temperature of the standard atmosphere at the altitude |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double standard_atm_temperature;
    int32_t code = rm_psychro_standard_atm_temperature_si(1000.0, &standard_atm_temperature);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("standard_atm_temperature = %.9g\n", standard_atm_temperature);
    return 0;
}
```

```text
standard_atm_temperature = 8.5
```

- **Method:** It applies the published standard-atmosphere formula for temperature.

### `station_pressure`

**In plain words:** Tells you the pressure that a barometer shows at your height, when you know the sea-level pressure of a weather report. It is the reverse of `sea_level_pressure`.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_station_pressure_si(double sea_level_pressure, double altitude, double t_dry_bulb, double *out_station_pressure);
int32_t rm_psychro_station_pressure_ip(double sea_level_pressure, double altitude, double t_dry_bulb, double *out_station_pressure);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_station_pressure_si_f32(float sea_level_pressure, float altitude, float t_dry_bulb, float *out_station_pressure);
int32_t rm_psychro_station_pressure_ip_f32(float sea_level_pressure, float altitude, float t_dry_bulb, float *out_station_pressure);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sea_level_pressure` | `double` (`float` in f32) | Pa | pressure reduced to sea level | no limit in the code; the tests cover 30000 to 110000 |
| `altitude` | `double` (`float` in f32) | m | height above sea level | no limit in the code; the tests cover -500 to 10000 |
| `t_dry_bulb` | `double` (`float` in f32) | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_station_pressure` | `double *` (`float *` in f32) | Pa | Observed pressure at the station altitude |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - The mean temperature of the air column, found from `t_dry_bulb` and `altitude`, is at or below absolute zero, or the result overflows. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double station_pressure;
    int32_t code = rm_psychro_station_pressure_si(101325.0, 1000.0, 25.0, &station_pressure);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("station_pressure = %.9g\n", station_pressure);
    return 0;
}
```

```text
station_pressure = 90466.6733
```

- **Method:** It applies the hypsometric formula with the mean temperature of the air column.

### `t_celsius_from_t_kelvin`

**In plain words:** Changes a temperature from kelvin to degrees Celsius. Use it to show an absolute temperature in a common scale.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_t_celsius_from_t_kelvin_si(double t_kelvin, double *out_t_celsius);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_t_celsius_from_t_kelvin_si_f32(float t_kelvin, float *out_t_celsius);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_kelvin` | `double` (`float` in f32) | K | temperature in kelvin | no limit in the code; the tests cover 173.15 to 473.15 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_t_celsius` | `double *` (`float *` in f32) | degC | Temperature in degrees Celsius |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double t_celsius;
    int32_t code = rm_psychro_t_celsius_from_t_kelvin_si(293.15, &t_celsius);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("t_celsius = %.9g\n", t_celsius);
    return 0;
}
```

```text
t_celsius = 20
```

- **Method:** It subtracts 273.15 from the input.

### `t_dew_point_from_hum_ratio`

**In plain words:** Tells you the dew point when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_t_dew_point_from_hum_ratio_si(double t_dry_bulb, double hum_ratio, double pressure, double *out_t_dew_point);
int32_t rm_psychro_t_dew_point_from_hum_ratio_ip(double t_dry_bulb, double hum_ratio, double pressure, double *out_t_dew_point);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_t_dew_point_from_hum_ratio_si_f32(float t_dry_bulb, float hum_ratio, float pressure, float *out_t_dew_point);
int32_t rm_psychro_t_dew_point_from_hum_ratio_ip_f32(float t_dry_bulb, float hum_ratio, float pressure, float *out_t_dew_point);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `double` (`float` in f32) | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `hum_ratio` | `double` (`float` in f32) | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | `double` (`float` in f32) | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_t_dew_point` | `double *` (`float *` in f32) | degC | Dew-point temperature |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is outside -100 to 200, or the vapour pressure has no dew point in -100 to 200. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. This is very rare. Change the inputs a little.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double t_dew_point;
    int32_t code = rm_psychro_t_dew_point_from_hum_ratio_si(25.0, 0.01, 101325.0, &t_dew_point);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("t_dew_point = %.9g\n", t_dew_point);
    return 0;
}
```

```text
t_dew_point = 14.0453687
```

- **Method:** It converts the humidity ratio to a vapour pressure, then searches by bisection for the dew point.

### `t_dew_point_from_rel_hum`

**In plain words:** Tells you the temperature at which the air starts to drop water, when you know the temperature and the relative humidity. Use it to check if a wall or a pipe will get wet.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_t_dew_point_from_rel_hum_si(double t_dry_bulb, double rel_hum, double *out_t_dew_point);
int32_t rm_psychro_t_dew_point_from_rel_hum_ip(double t_dry_bulb, double rel_hum, double *out_t_dew_point);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_t_dew_point_from_rel_hum_si_f32(float t_dry_bulb, float rel_hum, float *out_t_dew_point);
int32_t rm_psychro_t_dew_point_from_rel_hum_ip_f32(float t_dry_bulb, float rel_hum, float *out_t_dew_point);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `double` (`float` in f32) | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `rel_hum` | `double` (`float` in f32) | 1 | relative humidity, as a fraction (0.5 means 50 %) | 0 to 1 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_t_dew_point` | `double *` (`float *` in f32) | degC | Dew-point temperature |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `t_dry_bulb` or `rel_hum` is outside its range, or `rel_hum` gives a vapour pressure below saturation at -100 degC. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. This is very rare. Change the inputs a little.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double t_dew_point;
    int32_t code = rm_psychro_t_dew_point_from_rel_hum_si(25.0, 0.5, &t_dew_point);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("t_dew_point = %.9g\n", t_dew_point);
    return 0;
}
```

```text
t_dew_point = 13.8639733
```

- **Method:** It finds the vapour pressure, then searches by bisection for the temperature where that pressure is the saturation pressure.

### `t_dew_point_from_t_wet_bulb`

**In plain words:** Tells you the dew point when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_t_dew_point_from_t_wet_bulb_si(double t_dry_bulb, double t_wet_bulb, double pressure, double *out_t_dew_point);
int32_t rm_psychro_t_dew_point_from_t_wet_bulb_ip(double t_dry_bulb, double t_wet_bulb, double pressure, double *out_t_dew_point);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_t_dew_point_from_t_wet_bulb_si_f32(float t_dry_bulb, float t_wet_bulb, float pressure, float *out_t_dew_point);
int32_t rm_psychro_t_dew_point_from_t_wet_bulb_ip_f32(float t_dry_bulb, float t_wet_bulb, float pressure, float *out_t_dew_point);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `double` (`float` in f32) | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `t_wet_bulb` | `double` (`float` in f32) | degC | wet-bulb temperature (what a thermometer with a wet cloth on its tip shows) | -100 to 200, and not above the dry-bulb temperature |
| `pressure` | `double` (`float` in f32) | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_t_dew_point` | `double *` (`float *` in f32) | degC | Dew-point temperature |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - A temperature that the calculation needs is outside -100 to 200 degC, or `pressure` is 0 or below. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - `t_wet_bulb` is above `t_dry_bulb`, or `pressure` is not above the saturation pressure that the calculation needs. The error kind is `inconsistent_inputs`. Pass inputs that agree with each other.
  - The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. This is very rare. Change the inputs a little.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double t_dew_point;
    int32_t code = rm_psychro_t_dew_point_from_t_wet_bulb_si(25.0, 18.0, 101325.0, &t_dew_point);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("t_dew_point = %.9g\n", t_dew_point);
    return 0;
}
```

```text
t_dew_point = 14.0722392
```

- **Method:** It finds the humidity ratio from the wet bulb, then the dew point from that ratio.

### `t_dew_point_from_vap_pres`

**In plain words:** Tells you the dew point when you know the vapour pressure. Use it when your data is a pressure of water vapour.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_t_dew_point_from_vap_pres_si(double t_dry_bulb, double vap_pres, double *out_t_dew_point);
int32_t rm_psychro_t_dew_point_from_vap_pres_ip(double t_dry_bulb, double vap_pres, double *out_t_dew_point);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_t_dew_point_from_vap_pres_si_f32(float t_dry_bulb, float vap_pres, float *out_t_dew_point);
int32_t rm_psychro_t_dew_point_from_vap_pres_ip_f32(float t_dry_bulb, float vap_pres, float *out_t_dew_point);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `double` (`float` in f32) | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `vap_pres` | `double` (`float` in f32) | Pa | partial pressure of the water vapour in the air | 0.0014051 to 1555074 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_t_dew_point` | `double *` (`float *` in f32) | degC | Dew-point temperature |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `vap_pres` or `t_dry_bulb` is outside its range. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. This is very rare. Change the inputs a little.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double t_dew_point;
    int32_t code = rm_psychro_t_dew_point_from_vap_pres_si(25.0, 1600.0, &t_dew_point);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("t_dew_point = %.9g\n", t_dew_point);
    return 0;
}
```

```text
t_dew_point = 14.0128201
```

- **Method:** It searches by bisection for the temperature where the saturation pressure equals the vapour pressure.

### `t_dry_bulb_from_enthalpy_and_hum_ratio`

**In plain words:** Tells you the air temperature when you know the heat content and the humidity ratio. Use it to undo a moist-air enthalpy calculation.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si(double enthalpy, double hum_ratio, double *out_t_dry_bulb);
int32_t rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip(double enthalpy, double hum_ratio, double *out_t_dry_bulb);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32(float enthalpy, float hum_ratio, float *out_t_dry_bulb);
int32_t rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32(float enthalpy, float hum_ratio, float *out_t_dry_bulb);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enthalpy` | `double` (`float` in f32) | J/kg | enthalpy of the moist air (heat content) per kg of dry air | no limit in the code; the tests cover -60000 to 2400000 |
| `hum_ratio` | `double` (`float` in f32) | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_t_dry_bulb` | `double *` (`float *` in f32) | degC | Dry-bulb temperature |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `hum_ratio` is negative or the result is not finite. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double t_dry_bulb;
    int32_t code = rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si(50000.0, 0.01, &t_dry_bulb);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("t_dry_bulb = %.9g\n", t_dry_bulb);
    return 0;
}
```

```text
t_dry_bulb = 24.3900059
```

- **Method:** It solves the enthalpy equation for the temperature.

### `t_dry_bulb_from_moist_air_volume_and_hum_ratio`

**In plain words:** Tells you the air temperature when you know the volume of the air and the humidity ratio. Use it to undo a moist-air volume calculation.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si(double volume, double hum_ratio, double pressure, double *out_t_dry_bulb);
int32_t rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip(double volume, double hum_ratio, double pressure, double *out_t_dry_bulb);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_f32(float volume, float hum_ratio, float pressure, float *out_t_dry_bulb);
int32_t rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32(float volume, float hum_ratio, float pressure, float *out_t_dry_bulb);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | `double` (`float` in f32) | m3/kg | volume of the moist air per kg of dry air | no limit in the code; the tests cover 0.5 to 1.5 |
| `hum_ratio` | `double` (`float` in f32) | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | `double` (`float` in f32) | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_t_dry_bulb` | `double *` (`float *` in f32) | degC | Dry-bulb temperature |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `hum_ratio` is negative, `pressure` is 0 or below, or the result is not finite. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double t_dry_bulb;
    int32_t code = rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si(0.86, 0.01, 101325.0, &t_dry_bulb);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("t_dry_bulb = %.9g\n", t_dry_bulb);
    return 0;
}
```

```text
t_dry_bulb = 25.6236689
```

- **Method:** It solves the ideal gas law for the temperature.

### `t_fahrenheit_from_t_rankine`

**In plain words:** Changes a temperature from degrees Rankine to degrees Fahrenheit. Use it to show an absolute IP temperature in a common scale.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_t_fahrenheit_from_t_rankine_ip(double t_rankine, double *out_t_fahrenheit);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_t_fahrenheit_from_t_rankine_ip_f32(float t_rankine, float *out_t_fahrenheit);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_rankine` | `double` (`float` in f32) | degR | temperature in degrees Rankine | no limit in the code; the tests cover 311.67 to 851.67 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_t_fahrenheit` | `double *` (`float *` in f32) | degF | Temperature in degrees Fahrenheit |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - The shift gives a result that is not finite. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double t_fahrenheit;
    int32_t code = rm_psychro_t_fahrenheit_from_t_rankine_ip(530.0, &t_fahrenheit);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("t_fahrenheit = %.9g\n", t_fahrenheit);
    return 0;
}
```

```text
t_fahrenheit = 70.33
```

- **Method:** It subtracts 459.67 from the input.

### `t_kelvin_from_t_celsius`

**In plain words:** Changes a temperature from degrees Celsius to kelvin. Use it when a formula needs absolute temperature.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_t_kelvin_from_t_celsius_si(double t_celsius, double *out_t_kelvin);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_t_kelvin_from_t_celsius_si_f32(float t_celsius, float *out_t_kelvin);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_celsius` | `double` (`float` in f32) | degC | temperature in degrees Celsius | no limit in the code; the tests cover -100 to 200 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_t_kelvin` | `double *` (`float *` in f32) | K | Temperature in kelvin |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double t_kelvin;
    int32_t code = rm_psychro_t_kelvin_from_t_celsius_si(20.0, &t_kelvin);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("t_kelvin = %.9g\n", t_kelvin);
    return 0;
}
```

```text
t_kelvin = 293.15
```

- **Method:** It adds 273.15 to the input.

### `t_rankine_from_t_fahrenheit`

**In plain words:** Changes a temperature from degrees Fahrenheit to degrees Rankine. Use it for work in inch-pound (IP) units.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_t_rankine_from_t_fahrenheit_ip(double t_fahrenheit, double *out_t_rankine);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_t_rankine_from_t_fahrenheit_ip_f32(float t_fahrenheit, float *out_t_rankine);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_fahrenheit` | `double` (`float` in f32) | degF | temperature in degrees Fahrenheit | no limit in the code; the tests cover -148 to 392 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_t_rankine` | `double *` (`float *` in f32) | degR | Temperature in degrees Rankine |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - The shift gives a result that is not finite. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double t_rankine;
    int32_t code = rm_psychro_t_rankine_from_t_fahrenheit_ip(68.0, &t_rankine);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("t_rankine = %.9g\n", t_rankine);
    return 0;
}
```

```text
t_rankine = 527.67
```

- **Method:** It adds 459.67 to the input.

### `t_wet_bulb_from_hum_ratio`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_t_wet_bulb_from_hum_ratio_si(double t_dry_bulb, double hum_ratio, double pressure, double *out_t_wet_bulb);
int32_t rm_psychro_t_wet_bulb_from_hum_ratio_ip(double t_dry_bulb, double hum_ratio, double pressure, double *out_t_wet_bulb);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_t_wet_bulb_from_hum_ratio_si_f32(float t_dry_bulb, float hum_ratio, float pressure, float *out_t_wet_bulb);
int32_t rm_psychro_t_wet_bulb_from_hum_ratio_ip_f32(float t_dry_bulb, float hum_ratio, float pressure, float *out_t_wet_bulb);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `double` (`float` in f32) | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `hum_ratio` | `double` (`float` in f32) | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | `double` (`float` in f32) | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_t_wet_bulb` | `double *` (`float *` in f32) | degC | Wet-bulb temperature |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `hum_ratio` is negative, `pressure` is 0 or below, a temperature that the solver needs is outside -100 to 200 degC, or the vapour pressure has no dew point in that range. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. This is very rare. Change the inputs a little.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double t_wet_bulb;
    int32_t code = rm_psychro_t_wet_bulb_from_hum_ratio_si(25.0, 0.01, 101325.0, &t_wet_bulb);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("t_wet_bulb = %.9g\n", t_wet_bulb);
    return 0;
}
```

```text
t_wet_bulb = 17.9856743
```

- **Method:** It searches by bisection for the wet bulb whose humidity ratio equals the input.

### `t_wet_bulb_from_rel_hum`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the temperature, the relative humidity and the pressure. Use it for cooling and heat-stress work.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_t_wet_bulb_from_rel_hum_si(double t_dry_bulb, double rel_hum, double pressure, double *out_t_wet_bulb);
int32_t rm_psychro_t_wet_bulb_from_rel_hum_ip(double t_dry_bulb, double rel_hum, double pressure, double *out_t_wet_bulb);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_t_wet_bulb_from_rel_hum_si_f32(float t_dry_bulb, float rel_hum, float pressure, float *out_t_wet_bulb);
int32_t rm_psychro_t_wet_bulb_from_rel_hum_ip_f32(float t_dry_bulb, float rel_hum, float pressure, float *out_t_wet_bulb);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `double` (`float` in f32) | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `rel_hum` | `double` (`float` in f32) | 1 | relative humidity, as a fraction (0.5 means 50 %) | 0 to 1 |
| `pressure` | `double` (`float` in f32) | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_t_wet_bulb` | `double *` (`float *` in f32) | degC | Wet-bulb temperature |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `t_dry_bulb` or `rel_hum` is outside its range, `pressure` is 0 or below, or the solver needs a temperature outside -100 to 200 degC. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - The vapour pressure is not below `pressure`. The error kind is `inconsistent_inputs`. Pass inputs that agree with each other.
  - The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. This is very rare. Change the inputs a little.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double t_wet_bulb;
    int32_t code = rm_psychro_t_wet_bulb_from_rel_hum_si(25.0, 0.5, 101325.0, &t_wet_bulb);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("t_wet_bulb = %.9g\n", t_wet_bulb);
    return 0;
}
```

```text
t_wet_bulb = 17.8893423
```

- **Method:** It finds the humidity ratio, then searches by bisection for the wet bulb that gives that ratio.

### `t_wet_bulb_from_t_dew_point`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the dew point. Use it when a dew-point sensor is your source.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_t_wet_bulb_from_t_dew_point_si(double t_dry_bulb, double t_dew_point, double pressure, double *out_t_wet_bulb);
int32_t rm_psychro_t_wet_bulb_from_t_dew_point_ip(double t_dry_bulb, double t_dew_point, double pressure, double *out_t_wet_bulb);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_t_wet_bulb_from_t_dew_point_si_f32(float t_dry_bulb, float t_dew_point, float pressure, float *out_t_wet_bulb);
int32_t rm_psychro_t_wet_bulb_from_t_dew_point_ip_f32(float t_dry_bulb, float t_dew_point, float pressure, float *out_t_wet_bulb);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `double` (`float` in f32) | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `t_dew_point` | `double` (`float` in f32) | degC | dew-point temperature (the temperature at which the air starts to drop water) | -100 to 200, and not above the dry-bulb temperature |
| `pressure` | `double` (`float` in f32) | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_t_wet_bulb` | `double *` (`float *` in f32) | degC | Wet-bulb temperature |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - A temperature that the calculation needs is outside -100 to 200 degC, or `pressure` is 0 or below. The error kind is `out_of_range`. Pass a value inside the allowed range.
  - `t_dew_point` is above `t_dry_bulb`, or `pressure` is not above the saturation pressure that the calculation needs. The error kind is `inconsistent_inputs`. Pass inputs that agree with each other.
  - The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. This is very rare. Change the inputs a little.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double t_wet_bulb;
    int32_t code = rm_psychro_t_wet_bulb_from_t_dew_point_si(25.0, 14.0, 101325.0, &t_wet_bulb);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("t_wet_bulb = %.9g\n", t_wet_bulb);
    return 0;
}
```

```text
t_wet_bulb = 17.9615192
```

- **Method:** It finds the humidity ratio from the dew point, then the wet bulb from that ratio.

### `vap_pres_from_hum_ratio`

**In plain words:** Tells you the vapour pressure of the air when you know the humidity ratio and the air pressure. Use it to move from a mass view to a pressure view of the water.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_vap_pres_from_hum_ratio_si(double hum_ratio, double pressure, double *out_vap_pres);
int32_t rm_psychro_vap_pres_from_hum_ratio_ip(double hum_ratio, double pressure, double *out_vap_pres);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_vap_pres_from_hum_ratio_si_f32(float hum_ratio, float pressure, float *out_vap_pres);
int32_t rm_psychro_vap_pres_from_hum_ratio_ip_f32(float hum_ratio, float pressure, float *out_vap_pres);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hum_ratio` | `double` (`float` in f32) | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | `double` (`float` in f32) | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_vap_pres` | `double *` (`float *` in f32) | Pa | Partial pressure of water vapour in moist air |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `hum_ratio` is negative or `pressure` is 0 or below. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double vap_pres;
    int32_t code = rm_psychro_vap_pres_from_hum_ratio_si(0.01, 101325.0, &vap_pres);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("vap_pres = %.9g\n", vap_pres);
    return 0;
}
```

```text
vap_pres = 1603.38321
```

- **Method:** It splits the total pressure in proportion to the amounts of water and dry air.

### `vap_pres_from_rel_hum`

**In plain words:** Tells you how much water vapour the air holds, as a pressure, when you know the temperature and the relative humidity. Use it when a sensor gives relative humidity.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_vap_pres_from_rel_hum_si(double t_dry_bulb, double rel_hum, double *out_vap_pres);
int32_t rm_psychro_vap_pres_from_rel_hum_ip(double t_dry_bulb, double rel_hum, double *out_vap_pres);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_vap_pres_from_rel_hum_si_f32(float t_dry_bulb, float rel_hum, float *out_vap_pres);
int32_t rm_psychro_vap_pres_from_rel_hum_ip_f32(float t_dry_bulb, float rel_hum, float *out_vap_pres);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `double` (`float` in f32) | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `rel_hum` | `double` (`float` in f32) | 1 | relative humidity, as a fraction (0.5 means 50 %) | 0 to 1 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_vap_pres` | `double *` (`float *` in f32) | Pa | Partial pressure of water vapour in moist air |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `t_dry_bulb` or `rel_hum` is outside its range. A common cause is 50 for 50 %. Pass 0.5.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double vap_pres;
    int32_t code = rm_psychro_vap_pres_from_rel_hum_si(25.0, 0.5, &vap_pres);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("vap_pres = %.9g\n", vap_pres);
    return 0;
}
```

```text
vap_pres = 1584.60824
```

- **Method:** It multiplies the saturation pressure by the relative humidity.

### `vap_pres_from_t_dew_point`

**In plain words:** Tells you how much water vapour the air holds when you know its dew point. Use it when a dew-point sensor is your source.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_vap_pres_from_t_dew_point_si(double t_dew_point, double *out_vap_pres);
int32_t rm_psychro_vap_pres_from_t_dew_point_ip(double t_dew_point, double *out_vap_pres);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_vap_pres_from_t_dew_point_si_f32(float t_dew_point, float *out_vap_pres);
int32_t rm_psychro_vap_pres_from_t_dew_point_ip_f32(float t_dew_point, float *out_vap_pres);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dew_point` | `double` (`float` in f32) | degC | dew-point temperature (the temperature at which the air starts to drop water) | -100 to 200 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_vap_pres` | `double *` (`float *` in f32) | Pa | Partial pressure of water vapour in moist air |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `t_dew_point` is outside -100 to 200. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double vap_pres;
    int32_t code = rm_psychro_vap_pres_from_t_dew_point_si(14.0, &vap_pres);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("vap_pres = %.9g\n", vap_pres);
    return 0;
}
```

```text
vap_pres = 1598.66917
```

- **Method:** It takes the saturation pressure at the dew point.

### `vapor_pressure_deficit`

**In plain words:** Tells you how much more water vapour the air could still take. Use it for plants, drying and other work where dryness of the air matters.

- **Call:** the C declarations from the header (f64):

```c
int32_t rm_psychro_vapor_pressure_deficit_si(double t_dry_bulb, double hum_ratio, double pressure, double *out_vapor_pressure_deficit);
int32_t rm_psychro_vapor_pressure_deficit_ip(double t_dry_bulb, double hum_ratio, double pressure, double *out_vapor_pressure_deficit);
```

  The single-precision functions end with `_f32`. They take `float` and write `float`:

```c
int32_t rm_psychro_vapor_pressure_deficit_si_f32(float t_dry_bulb, float hum_ratio, float pressure, float *out_vapor_pressure_deficit);
int32_t rm_psychro_vapor_pressure_deficit_ip_f32(float t_dry_bulb, float hum_ratio, float pressure, float *out_vapor_pressure_deficit);
```

- **Inputs:** C numbers passed by value. Units below are the SI units.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `double` (`float` in f32) | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `hum_ratio` | `double` (`float` in f32) | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | `double` (`float` in f32) | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

- **Result:** the function returns an `int32_t` code. 0 means success. The values go through these output pointers. No pointer may be `NULL`. You own the memory that they point to.

| Parameter | Type | Unit | Meaning |
|---|---|---|---|
| `out_vapor_pressure_deficit` | `double *` (`float *` in f32) | Pa | Vapour pressure deficit |

- **Errors:** the function returns a code that is not 0, and writes no output. A `NULL` output pointer gives code 5 (`null_pointer`).
  - An input is NaN (not a number) or infinite. The error kind is `non_finite`. Pass finite numbers.
  - `t_dry_bulb` is outside its range, `hum_ratio` is negative, or `pressure` is 0 or below. The error kind is `out_of_range`. Pass a value inside the allowed range.
- **Example:**

```c
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double vapor_pressure_deficit;
    int32_t code = rm_psychro_vapor_pressure_deficit_si(25.0, 0.01, 101325.0, &vapor_pressure_deficit);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("vapor_pressure_deficit = %.9g\n", vapor_pressure_deficit);
    return 0;
}
```

```text
vapor_pressure_deficit = 1565.83326
```

- **Method:** It subtracts the actual vapour pressure from the saturation pressure.

## Errors

Every function returns an `int32_t` code.

| Code | Meaning |
|---|---|
| 0 | success; every output is written |
| kind | an error that names no input |
| kind + 256 * (k + 1) | an error that names input k (0 for the first input) |
| 5 | an output pointer is `NULL` (kind `null_pointer`) |

Kinds: 1 `out_of_range`, 2 `inconsistent_inputs`, 3 `no_convergence`, 4 `non_finite`. On any error no output is written.

- `int32_t rm_psychro_error_kind(int32_t code)` returns the kind (the low byte of the code).
- `const char *rm_psychro_error_kind_name(int32_t code)` returns the name of the kind (`ok` for 0, `unknown` for an unknown kind).
- `const char *rm_psychro_version(void)` returns the version of the Rust crate.
- The input index is `code / 256 - 1`, when `code / 256` is not 0.
- All returned strings are static. You must not free them.

## Number types

- Inputs and outputs of the f64 functions are `double`. Those of the `_f32` functions are `float`.
- An `_f32` function widens the inputs to f64, computes in f64 and rounds each output once to `float`. A `float` input such as `0.1f` is not the `double` value 0.1.
- Every output pointer is required. It must not be `NULL`. It must be aligned and writable for one value of its type. The caller owns that memory. The library allocates nothing.
- If two output pointers are the same, the library writes the outputs in the order of the declaration.
- Relative humidity and degree of saturation are ratios (0 to 1).
- The `_si` functions use degC (K for the Kelvin conversions), Pa, kg/kg, J/kg (per mass of dry air), m3/kg, kg/m3 and m. The `_ip` functions use degF (degR for the Rankine conversions), psi, lb/lb, Btu/lb, ft3/lb, lb/ft3 and ft.
- The library has no global state. Any number of threads can call any function at the same time, if no two calls write to the same output object.

Each function that takes real numbers has three more forms. They are in `ricemath_psychro_forms.h`. The name is the name of the plain function and the ending of the form. The file `capi/generated/forms.rs` and that header are written by `tools/gen_capi_forms.py` from `docs/number-forms.tsv`. The step `tools/gate.d/12-number-forms.sh` checks them.

- `_f32` takes and gives `float`. A result that is not in the range of `float` is an error (kind 4).
- `_ratio` takes the structure `rm_ratio { int64_t num; int64_t den; }` for each real parameter. The library rounds each ratio one time to `double`. A denominator of 0 is an error.
- `_i64` takes an `int64_t` for each real parameter. It is necessary because C changes an `int64_t` to `double` with no message, also above 2^53. `_i64` gives an error for a number that `double` cannot hold, for example 2^53 + 1. An `int32_t` goes into `_i64` with no loss.
- A result that is exact (`mix_fraction_for_humidity` and `bypass_factor_of`) is an `rm_ratio` in `_ratio` and `_i64`. A result that does not fit in an `rm_ratio` is an error. All other results stay `double`.
- An error code names the input that was refused, as for the plain function.

```c
int32_t band = 0;
rm_psychro_humidex_band_f32(33.9f, &band);   /* band = 2 */
rm_psychro_humidex_band_i64(34, &band);      /* band = 2 */
rm_ratio w = {0, 0};
rm_psychro_mix_fraction_for_humidity_si_ratio((rm_ratio){1, 100}, (rm_ratio){1, 250}, (rm_ratio){1, 125}, &w);
/* w = 2/3: w.num = 2, w.den = 3 */
```

These functions have none of these forms, because the forms would need an allocation by the library for the converted array: the `_batch` and `_batch_stats` functions (arrays), `rm_psychro_stats_init` and `rm_psychro_stats_merge` (structures), and the `_u` uncertain functions (their own number type). The functions of the `_si_f32` family and the comfort `_f32` functions have the `_f32` form already.

## Accuracy

The library was compared with a calculation that uses 50 digits, on every test row of the 45 functions. It was also compared with PsychroLib, another library, and with table values.
In f64, every row is inside the limit of its function. The largest relative error against the 50-digit calculation is 5.19e-10. Two temperature conversions have results near 0, where a relative error has no meaning. For them the largest absolute error is 2.84e-14 degrees.
The C functions give the same results as the Rust functions on every f64 and f32 test row, at the tolerances of the specs.
See also: the formulas are those of the ASHRAE Handbook, Fundamentals (2017), chapter 1, as cited by PsychroLib.
This is an alpha release. No standards body certifies or approves this library. It does not replace a check by a qualified person.

## Prebuilt archives

Prebuilt C archives are on the releases page: https://github.com/ricemath/ricemath-psychro/releases

Each archive is named `ricemath-psychro-capi-<version>-<target>.tar.gz`. On Windows, the name ends in `.zip`.

These archives are available. Use the first one unless you know that your processor has a higher level.

| Archive | Processor | Use |
| --- | --- | --- |
| `ricemath-psychro-capi-<version>-<target>` | any processor of the target (baseline) | normal, recommended |
| `ricemath-psychro-capi-<version>-<target>-x86-64-v3` | x86-64-v3 (AVX2) | Linux and Windows on x86-64 only |
| `ricemath-psychro-capi-<version>-<target>-x86-64-v4` | x86-64-v4 (AVX-512) | Linux and Windows on x86-64 only |

The baseline targets are:

- `x86_64-unknown-linux-gnu`
- `aarch64-unknown-linux-gnu`
- `x86_64-apple-darwin`
- `aarch64-apple-darwin`
- `x86_64-pc-windows-msvc`
- `aarch64-pc-windows-msvc`

The level archives have no fused multiply-add, so their results have the same bits as the baseline archive. A level archive is replayed against the baseline results before release. If no runner has the processor level, the release text says that the archive was built and not run.

To see the level of a processor on Linux, run `/lib64/ld-linux-x86-64.so.2 --help`. The list at the end shows `x86-64-v3 (supported, searched)` and similar lines. A program stops on a processor below the level of its archive.

Each archive holds the header in `include/`, the shared and static libraries in `lib/`, and the license files.

Each release also has a file named `SHA256SUMS.txt`. Download it with the archives. Then run this command in the same folder:

```
sha256sum -c SHA256SUMS.txt
```

## Release notes

### [0.1.0] - 2026-12-08 (Rust crate)

- The C library `ricemath-psychro-capi` (`capi/`) has every function in SI and IP, in f64 and f32, with a header and `docs/c-api.md`. It also builds without the standard library for Cortex-M4F and M7 chips. It is in this repository only, not in a package registry.

See the full list in [CHANGELOG.md](https://github.com/ricemath/ricemath-psychro/blob/main/CHANGELOG.d/_frame.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-psychro/issues).

## Numbers with an uncertainty

Include `ricemath_psychro_uncertain.h` when you want standard deviations with
results. Each input is a measured number in the same order as the plain call.
A standard deviation uses the input unit; for temperature it is a difference.
An exact input has standard deviation zero.

| Plain call | Call with an uncertainty |
|---|---|
| `rm_psychro_vap_pres_from_rel_hum_si(25, 0.5, &plain)` | `rm_psychro_vap_pres_from_rel_hum_si_u(t, rh, &out)` |

```c
#include "ricemath_psychro_uncertain.h"
#include <stdio.h>

int main(void)
{
    double plain;
    rm_measured t = {25, 0.2}, rh = {0.5, 0.02};
    rm_measured_out out;
    int32_t status = rm_psychro_vap_pres_from_rel_hum_si(25, 0.5, &plain);
    if (status != 0) { return 1; }
    status = rm_psychro_vap_pres_from_rel_hum_si_u(t, rh, &out);
    if (status != 0) {
        puts(rm_psychro_error_kind_name(status));
        return 1;
    }
    printf("%g +/- %g\n", out.value, out.std_dev);
    /* Always read note, even when status is zero. */
    if (out.note != 0) { puts(rm_psychro_note_text(out.note)); }
    return 0;
}
```

The nominal value has the same bits as the plain result. The `_f32_u` calls
use `rm_measured_f32` and `rm_measured_out_f32`. These shared C layouts are
frozen and guarded separately, so another ricemath library can use the same
measured input.

Always read each output's `note`. Zero means nothing to report. Otherwise the
low byte is the kind, and `note / 256` is the input position, counting from one.
Position zero means a formula seam without a named input. Kind 1 (`near_limit`)
means the result is available, but an input's nominal value plus or minus two
standard deviations leaves its range, or the formula has a nearby corner.
Kind 2 (`unavailable`) means a nearby jump prevents that output from having a
usable uncertainty; its value and standard deviation are NaN. Other bundle
outputs remain available. `rm_psychro_note_text` returns static text describing
the note and, for an input limit, its position in the declaration.

Warnings and partially unavailable bundles return status zero. A jump of the
only output returns error kind 8 (`unavailable`). Error kind 6 (`bad_std_dev`)
names an input whose standard deviation is negative, infinite or NaN; kind 7
is `bad_correlation`. Existing error kinds keep their meanings. An error writes
nothing to output memory. Every output pointer is required.

At a corner, propagation compares the complete gradients on all nearby sides.
It uses the largest standard deviation plus the calculated step, scaling that
side's gradient to agree. A larger step makes the affected output unavailable.

### Linked inputs and gradients

The lower-level `_propagate` and `_f32_propagate` calls take arrays:

```c
const double value[2] = {25, 0.5};
const double std_dev[2] = {0.2, 0.02};
const double corr[4] = {1, 0.5, 0.5, 1};
double out_value, out_std_dev, out_grad[2];
int32_t out_note;
int32_t status = rm_psychro_vap_pres_from_rel_hum_si_propagate(
    value, std_dev, corr, &out_value, &out_std_dev, &out_note, out_grad);
```

Inputs follow the plain function's order. The correlation matrix has `n * n`
entries in row-major order; use `NULL` for independent inputs. Output arrays
follow the plain C function's output order. The optional gradient has
`outputs * inputs` entries in row-major order; use `NULL` to omit it. Exact
inputs have zero gradient entries. All other pointers are required, aligned,
and valid for their documented lengths. Outputs must be writable. The output
variance is the sum of `g[i] * g[j] * std_dev[i] * std_dev[j] * corr[i,j]`.

The method is first order. Near a corner, the larger +/- is given with a `near_limit` warning.
See [numbers with an uncertainty](https://github.com/ricemath/ricemath-psychro/blob/main/docs/guide/numbers-with-an-uncertainty.md) for the same terms and worked examples in each language.

## Comfort indices and air processes with an uncertainty

The header `ricemath_psychro_comfort_uncertain.h` has 14 functions. Each takes one `rm_measured` (value and standard deviation) for each input and writes `rm_measured_out` results.

- `rm_psychro_heat_index_f_u`, `rm_psychro_heat_index_c_u`, `rm_psychro_wind_chill_f_u`, `rm_psychro_wind_chill_c_u`, `rm_psychro_humidex_u` and `rm_psychro_humidex_from_rh_u` take two measured inputs, `double fit_uncertainty` (in the unit of the result) and one output. The `_f32` form takes `rm_measured_f32` and writes `rm_measured_out_f32`.
- `rm_psychro_mix_streams_si_u` and `rm_psychro_coil_loads_si_u` write `rm_psychro_mix_result_u` and `rm_psychro_coil_loads_u`. `mix_streams` takes `double pressure`. The IP forms have no uncertainty form.
- The inputs are independent. These functions have no correlation argument and no `_propagate` form, because the Rust functions have none.
- A NULL output gives code 5. A negative or non-finite standard deviation gives `6 + 256 * position`. Other errors have the code of the plain function. On error nothing is written.

## Technical notes

The C library is a thin layer over the Rust crate `ricemath-psychro`. Each C function checks its output pointers, calls the Rust function of the same name and writes the result. It adds no formula of its own.
The header is generated by `tools/gen_capi.py` from the specs; do not edit it. The gate replays every f64 and f32 fixture row through the C functions in a C99 program (`capi/tests/replay.c`), at the tolerances of the specs.

The table of all functions, with their inputs, outputs and units, is [docs/generated/c-functions.md](https://github.com/ricemath/ricemath-psychro/blob/main/docs/generated/c-functions.md).

### Example program of the gate

The complete program is `capi/examples/example.c`. The gate compiles it with `cc -std=c99 -Wall -Wextra -Werror -pedantic`, links it with the static and with the shared library, runs it, and compares its output with the block below. If the two differ, the gate fails.

<!-- expected output of capi/examples/example.c; tools/gate.sh compares it -->
```text
humidity ratio 0.009881 kg/kg, wet bulb 17.889 degC, dew point 13.864 degC
enthalpy 50322.0 J/kg, volume 0.8580 m3/kg
f32 humidity ratio 0.009881 kg/kg
IP wet bulb 64.196 degF
rel_hum 1.5: code 513, kind out_of_range, input 1
```

The last line shows an error: `rel_hum` (input 1) is outside 0 to 1, so the code is 1 + 256 * 2 = 513 and the output is not written.

### Threads

The library has no global state and no lock. Any number of threads can call any function at the
same time. Only one rule applies: two calls that run at the same time must not write to the same
output object. The gate runs `capi/tests/threads.c`: 4 threads call 3 functions (a closed
function, a composite function with an iteration and a bundle) 100000 times each, and every
result is bit-equal to the result of one thread.

### Names

Each function of the Rust crate has up to four C functions:
`rm_psychro_<name>_<units>` (f64) and `rm_psychro_<name>_<units>_f32` (f32), where `<name>` is the
Rust name and `<units>` is `si` or `ip`. Example: `rm_psychro_t_wet_bulb_from_rel_hum_ip_f32`.
The inputs come first, in the order of the Rust function. Then follows one output pointer for each
output, named `out_<output>`, in spec order. A bundle (`calc_from_*`) has seven output pointers.
Each function returns an `int32_t` code.

### Microcontrollers (no_std static library)

Install the target as an owner or toolchain setup step; the offline gate does not install it:

```sh
rustup target add thumbv7em-none-eabihf
```

Build only the static library, without the default `std` feature:

```sh
cargo rustc --offline --release -p ricemath-psychro-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

The output is `target/thumbv7em-none-eabihf/release/libricemath_psychro_capi.a`.
Use the same header, `capi/generated/ricemath_psychro.h`. The C code must use the target's
hard-float ABI, for example `-mthumb -mcpu=cortex-m4 -mfloat-abi=hard -mfpu=fpv4-sp-d16`.
Link without `-ldl -lpthread -lm`. The library allocates nothing and has no global state.
The f32 functions compute internally in f64; on controllers with only single-precision
hardware, those operations run in software (README.md, "Embedded use").

The core functions return errors and do not panic. For bare-metal builds without `std`,
the static library supplies a panic handler that spins forever: it is the last Rust artifact
of a firmware image and must hold the handler. A firmware links one Rust static library only.

The gate compiles the header freestanding and checks that the header names equal the
exported symbols of both the host library and this Cortex-M static library. The machine
field of the Cortex-M library is `arm`.

## Whole-task functions

The header `ricemath_psychro_whole_task.h` has `rm_psychro_air_state_si`.

**In plain words:** One call gives the whole state of moist air in the struct `rm_psychro_air_state`.

**Inputs:** `t_dry_bulb` in degC, `kind`, `second` and `pressure` in Pa. `kind` is `RM_PSYCHRO_AIR_INPUT_REL_HUM` (0, `second` is a fraction), `RM_PSYCHRO_AIR_INPUT_T_DEW_POINT` (1, degC) or `RM_PSYCHRO_AIR_INPUT_T_WET_BULB` (2, degC). `out` points to one `rm_psychro_air_state`. The 13 fields are all `double` and always set: `t_dry_bulb`, `pressure`, `rel_hum`, `hum_ratio`, `specific_hum`, `t_wet_bulb`, `t_dew_point`, `vap_pres`, `vapor_pressure_deficit`, `enthalpy`, `volume`, `density` and `degree_of_saturation`. There is no `f32` form. All inputs are plain numbers: a caller with measured inputs uses the uncertain forms of `calc_from_rel_hum`, `calc_from_t_dew_point` and `calc_from_t_wet_bulb`.

**Result:** 0 and the record in `*out`.

**It fails when:** the status is the code of the neighbours: 1 (out of range), 2, 3 or 4 plus 256 times the position of the bad input (`t_dry_bulb` 1, the second value 2, `pressure` 3); an unknown `kind` gives 1 + 256 * 2; a NULL `out` gives 5. On error nothing is written.

**Method:** It calls the Rust function `air_state`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
