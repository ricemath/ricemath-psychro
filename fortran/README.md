# Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-psychro/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-psychro/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-psychro/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-psychro/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-psychro/blob/main/docs/c-api.md) | [Ada](https://github.com/ricemath/ricemath-psychro/blob/main/docs/ada.md) | [Excel](https://github.com/ricemath/ricemath-psychro/blob/main/docs/excel.md) | [R](https://github.com/ricemath/ricemath-psychro/blob/main/r/README.md) | [COBOL](https://github.com/ricemath/ricemath-psychro/blob/main/cobol/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-psychro/blob/main/csharp/README.md) | [Perl](https://github.com/ricemath/ricemath-psychro/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-psychro/blob/main/java/README.md) | [Fortran](https://github.com/ricemath/ricemath-psychro/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-psychro/blob/main/docs/matlab.md) | [Kotlin](https://github.com/ricemath/ricemath-psychro/blob/main/kotlin/README.md) | [PHP](https://github.com/ricemath/ricemath-psychro/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-psychro/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-psychro/blob/main/vb/README.md)

Use `ricemath_psychro` and pass numbers in the units named by the function.
A status of zero means success. For example, saturation pressure at 25 degrees Celsius:

```fortran
use ricemath_psychro
real(c_double) :: pressure
integer(c_int32_t) :: code
code = psychro_sat_vap_pres_si(25.0_c_double, pressure)
```

Build the module with a Fortran 2008 compiler and link the C library of this
repository. The `_si` functions use SI units; `_ip` functions use IP units.
The `_f32` forms accept `real(c_float)` numbers.

## Example

This complete program uses the module and two functions of the comfort module. It prints the results and shows how an error is read. Save it as `example.f90`:

```fortran
program psychro_example
    use ricemath_psychro
    use ricemath_psychro_comfort
    implicit none
    real(c_double) :: p_sat, chill, humidex
    integer(c_int32_t) :: code

    code = psychro_sat_vap_pres_si(25.0_c_double, p_sat)
    if (code /= 0) stop 1
    write (*, '(a, f10.1, a)') "Saturation pressure at 25 C: ", p_sat, " Pa"
    code = psychro_wind_chill_c(-10.0_c_double, 20.0_c_double, chill)
    if (code /= 0) stop 1
    write (*, '(a, f8.2, a)') "Wind chill at -10 C and 20 km/h: ", chill, " C"
    code = psychro_humidex_from_rh(30.0_c_double, 0.6_c_double, humidex)
    if (code /= 0) stop 1
    write (*, '(a, f8.2)') "Humidex at 30 C and 60 % RH: ", humidex
    code = psychro_wind_chill_c(20.0_c_double, 20.0_c_double, chill)
    if (code /= 0) write (*, '(2a)') "Error: ", psychro_error_text(code)
end program psychro_example
```

Build the C library and compile the two Fortran modules, then compile and run the program:

```sh
cargo build --release -p ricemath-psychro-capi
gfortran -c -std=f2008 fortran/src/ricemath_psychro.f90
gfortran -c -std=f2008 fortran/src/ricemath_psychro_comfort.f90
gfortran -std=f2008 -o example example.f90 ricemath_psychro.o ricemath_psychro_comfort.o \
    target/release/libricemath_psychro_capi.a -ldl -lpthread -lm
./example
```

The output is:

```text
Saturation pressure at 25 C:     3169.2 Pa
Wind chill at -10 C and 20 km/h:   -17.84 C
Humidex at 30 C and 60 % RH:    38.76
Error: out_of_range
```

A status of zero means success. The last call uses 20 degC, which is above the 10 degC limit of the wind chill, so it returns `out_of_range`. The test is `tools/test_fortran_readme.sh`.

## Bulk calls with statistics

The module `ricemath_psychro_bulk` has `psychro_bulk_<function>_si` for six functions. Its arguments `out`, `status`, `stats` and `first_row` are optional. The C library calculates the statistics. Make `stats` (type `psychro_stats`) with `psychro_stats_init`, and join two parts with `psychro_stats_merge`. Each function returns the status code of the C library. A failed row has NaN in `out` and a status that is not zero, and it is left out of the statistics. The test is `fortran/test/bulk_stats.f90`. Link the C library with `-Wl,--whole-archive libricemath_psychro_capi.a -Wl,--no-whole-archive` when you use `fpm`.

## Numbers with uncertainty

Plain calls do not change. Replace each input number with `measured(value, std_dev)`
and each output with `measured_result`. The function name stays the same:

```fortran
! Plain call
code = psychro_sat_vap_pres_si(25.0_c_double, pressure)
! Call with uncertainty
block
    type(measured_result) :: result
    code = psychro_sat_vap_pres_si(measured(25.0_c_double, 0.1_c_double), result)
    if (code == 0) then
        print *, psychro_note_text(result)
        if (mod(result%note, 256) /= 2) print *, result%value, result%std_dev
    else
        print *, psychro_uncertain_error_text(code)
    end if
end block
```

`gradient` holds the partial derivatives in input order. An exact input has a
standard deviation of zero and a zero gradient entry. Temperature deviations
are temperature differences. Use `measured32` and `measured_result32` with `_f32`
functions. An optional `correlation` argument takes a square matrix with one row
and column for each input. Without it, inputs are independent.

Always read each output's note after success. `psychro_note_text(result)` names
an input for a `near_limit` warning. This warning gives a full result and status
zero. A note whose kind is 2 marks an unavailable output and explains the jump;
its numeric fields contain NaN. Other outputs remain available. A function with
only one output returns an error for a jump. Errors leave outputs unchanged.
A negative or nonfinite standard deviation returns `bad_std_dev`; the status
also encodes the input position as `code / 256`.

The method is first order. Near a corner, the larger +/- is given with a `near_limit` warning.
See [numbers with an uncertainty](https://github.com/ricemath/ricemath-psychro/blob/main/docs/guide/numbers-with-an-uncertainty.md) for the same terms and worked examples in each language.

## Comfort and air process functions in detail

Each section below has the plain words, the call, the inputs, the result and the errors of one function. The order is the order of the functions page.

### `psychro_heat_index_f`

**In plain words:** Tells you how hot the air feels when it is warm and humid. Use it for a weather station or a work-safety log.

**Call:**
```fortran
code = psychro_heat_index_f(t_f, rel_hum, out)   ! out: real(c_double)
```
**Inputs:**
- `t_f`: air temperature, in degF. Allowed: 80 or more.
- `rel_hum`: relative humidity as a fraction. Allowed: 0.4 to 1.

**Result:** Heat index, in degF.

**Errors:**
- `t_f` is below 80 or `rel_hum` is below 0.4 (the fitted range). The error kind is `out_of_range`.
- `rel_hum` is above 1 or below 0. The error kind is `out_of_range`.

### `psychro_heat_index_c`

**In plain words:** The same 'feels like' heat value, with the temperature in degC.

**Call:**
```fortran
code = psychro_heat_index_c(t_c, rel_hum, out)   ! out: real(c_double)
```
**Inputs:**
- `t_c`: air temperature, in degC. Allowed: 26.67 (80 degF) or more.
- `rel_hum`: relative humidity as a fraction. Allowed: 0.4 to 1.

**Result:** Heat index, in degC.

**Errors:**
- `t_c` is below 26.67 or `rel_hum` is below 0.4. The error kind is `out_of_range`.
- An input is NaN or infinite. The error kind is `non_finite`.

### `psychro_heat_index_f_or_air`

**In plain words:** Gives the heat index in degF, or the air temperature when the heat index does not apply.

**Call:**
```fortran
code = psychro_heat_index_f_or_air(t_f, rel_hum, out)   ! out: real(c_double)
```
**Inputs:**
- `t_f`: air temperature, in degF.
- `rel_hum`: relative humidity as a fraction, 0 to 1.

**Result:** Heat index, or `t_f` outside the fitted range.

**Errors:**
- An input is NaN or infinite, or `rel_hum` is outside 0 to 1.

### `psychro_heat_index_c_or_air`

**In plain words:** Gives the heat index in degC, or the air temperature when the heat index does not apply.

**Call:**
```fortran
code = psychro_heat_index_c_or_air(t_c, rel_hum, out)   ! out: real(c_double)
```
**Inputs:**
- `t_c`: air temperature, in degC.
- `rel_hum`: relative humidity as a fraction, 0 to 1.

**Result:** Heat index, or `t_c` outside the fitted range.

**Errors:**
- An input is NaN or infinite, or `rel_hum` is outside 0 to 1.

### `psychro_heat_index_in_fitted_range`

**In plain words:** Tells you whether the heat index formula applies to a temperature and humidity.

**Call:**
```fortran
code = psychro_heat_index_in_fitted_range(t_f, rel_hum, out)   ! out: integer(c_int32_t)
```
**Inputs:**
- `t_f`: air temperature, in degF.
- `rel_hum`: relative humidity as a fraction.

**Result:** `true` when `t_f` is 80 or more and `rel_hum` is 0.4 or more.

**Errors:**
- It does not fail. A NaN gives `false`.

### `psychro_wind_chill_f`

**In plain words:** Tells you how cold the air feels with the wind. Use it for cold-weather displays.

**Call:**
```fortran
code = psychro_wind_chill_f(t_f, v_mph, out)   ! out: real(c_double)
```
**Inputs:**
- `t_f`: air temperature, in degF. Allowed: 50 or less.
- `v_mph`: wind speed, in miles per hour. Allowed: more than 3.

**Result:** Wind chill, in degF.

**Errors:**
- `t_f` is above 50 or `v_mph` is 3 or less. The error kind is `out_of_range`.
- An input is NaN or infinite. The error kind is `non_finite`.

### `psychro_wind_chill_f_or_air`

**In plain words:** Gives the wind chill in degF, or the air temperature when the wind chill does not apply.

**Call:**
```fortran
code = psychro_wind_chill_f_or_air(t_f, v_mph, out)   ! out: real(c_double)
```
**Inputs:**
- `t_f`: air temperature, in degF.
- `v_mph`: wind speed, in miles per hour.

**Result:** Wind chill, or `t_f` outside the valid range.

**Errors:**
- An input is NaN or infinite.

### `psychro_wind_chill_c`

**In plain words:** The same wind chill, with the temperature in degC and the wind in km/h.

**Call:**
```fortran
code = psychro_wind_chill_c(t_c, v_kmh, out)   ! out: real(c_double)
```
**Inputs:**
- `t_c`: air temperature, in degC. Allowed: 10 or less.
- `v_kmh`: wind speed, in km/h. Allowed: more than 4.828032.

**Result:** Wind chill, in degC.

**Errors:**
- `t_c` is above 10 or `v_kmh` is too low. The error kind is `out_of_range`.
- An input is NaN or infinite. The error kind is `non_finite`.

### `psychro_wind_chill_c_or_air`

**In plain words:** Gives the wind chill in degC, or the air temperature when the wind chill does not apply.

**Call:**
```fortran
code = psychro_wind_chill_c_or_air(t_c, v_kmh, out)   ! out: real(c_double)
```
**Inputs:**
- `t_c`: air temperature, in degC.
- `v_kmh`: wind speed, in km/h.

**Result:** Wind chill, or `t_c` outside the valid range.

**Errors:**
- An input is NaN or infinite.

### `psychro_humidex`

**In plain words:** Tells you how hot and humid the air feels in the Canadian humidex scale.

**Call:**
```fortran
code = psychro_humidex(t_c, dew_point_c, out)   ! out: real(c_double)
```
**Inputs:**
- `t_c`: air temperature, in degC.
- `dew_point_c`: dew point, in degC. Allowed: above -273.15 and not above `t_c`.

**Result:** Humidex (a number on a degC-like scale).

**Errors:**
- `dew_point_c` is above `t_c`. The error kind is `inconsistent_inputs`.
- `dew_point_c` is at or below -273.15. The error kind is `out_of_range`.
- An input is NaN or infinite. The error kind is `non_finite`.

### `psychro_humidex_from_rh`

**In plain words:** The humidex from a temperature and a relative humidity.

**Call:**
```fortran
code = psychro_humidex_from_rh(t_c, rel_hum, out)   ! out: real(c_double)
```
**Inputs:**
- `t_c`: air temperature, in degC.
- `rel_hum`: relative humidity as a fraction, 0 to 1.

**Result:** Humidex.

**Errors:**
- The errors of the dew-point function and of humidex. A relative humidity outside 0 to 1 is `out_of_range`.

### `psychro_humidex_band`

**In plain words:** Puts a humidex value into one of five ranges.

**Call:**
```fortran
code = psychro_humidex_band(h, out)   ! out: integer(c_int32_t)
```
**Inputs:**
- `h`: a humidex value.

**Result:** One of `Under20`, `From20To29`, `From30To39`, `From40To45`, `Over45`.

**Errors:**
- It does not fail. A NaN gives `Under20`.

### `psychro_mix_streams`

**In plain words:** Mixes two air streams and gives the state of the mixture. Use it for return air and outside air.

**Call:**
```fortran
code = psychro_mix_streams_si(m1, t1, w1, m2, t2, w2, pressure, out)   ! out: type(rm_psychro_mix_result)
code = psychro_mix_streams_ip(m1, t1, w1, m2, t2, w2, pressure, out)   ! out: type(rm_psychro_mix_result)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `m1`, `m2` (dry-air flows, kg/s, above 0); `t1`, `t2` (degC); `w1`, `w2` (humidity ratios, kg/kg, 0 or more); `pressure` (Pa, above 0).

**Result:** A `MixResult` with the dry-air flow, the dry-bulb temperature, the humidity ratio, the enthalpy, the relative humidity and `fog`. When `fog` is true, liquid water forms; the state shown is the formal one and the true final state is not computed.

**Errors:** a flow is 0 or below, a humidity ratio is below 0, the pressure is 0 or below, or a number is not finite.

### `psychro_mix_fraction_for_temperature`

**In plain words:** Finds the share of stream 1 in the mixture that gives a wanted temperature.

**Call:**
```fortran
code = psychro_mix_fraction_for_temperature_si(t1, w1, t2, w2, t_target, pressure, out)   ! out: real(c_double)
code = psychro_mix_fraction_for_temperature_ip(t1, w1, t2, w2, t_target, pressure, out)   ! out: real(c_double)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `t1`, `w1`, `t2`, `w2`, `t_target` (degC) and `pressure` (Pa).

**Result:** The dry-air mass fraction of stream 1, from 0 to 1.

**Errors:** `t_target` is outside the two stream temperatures, or `t1` equals `t2`.

### `psychro_mix_fraction_for_humidity`

**In plain words:** Finds the share of stream 1 that gives a wanted humidity ratio: `(w_target - w2) / (w1 - w2)`.

**Call:**
```fortran
code = psychro_mix_fraction_for_humidity_si(w1, w2, w_target, out)   ! out: real(c_double)
code = psychro_mix_fraction_for_humidity_ip(w1, w2, w_target, out)   ! out: real(c_double)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `w1`, `w2`, `w_target` (kg/kg).

**Result:** The dry-air mass fraction of stream 1, from 0 to 1.

**Errors:** `w_target` is outside the two streams, or `w1` equals `w2`.

### `psychro_sensible_heat`

**In plain words:** The heat to warm or cool air when its humidity ratio does not change, in W for a flow in kg/s.

**Call:**
```fortran
code = psychro_sensible_heat_si(m, t_in, t_out, w, pressure, out)   ! out: real(c_double)
code = psychro_sensible_heat_ip(m, t_in, t_out, w, pressure, out)   ! out: real(c_double)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `m` (kg/s), `t_in`, `t_out` (degC), `w` (kg/kg), `pressure` (Pa).

**Result:** `m (h(t_out, w) - h(t_in, w))`; positive for heating.

**Errors:** `w` is below 0 or the pressure is 0 or below.

### `psychro_coil_loads`

**In plain words:** The condensate and the heat taken out by a cooling coil that also dries the air, split into a sensible and a latent part.

**Call:**
```fortran
code = psychro_coil_loads_si(m, t_in, w_in, t_out, w_out, t_condensate, out)   ! out: type(rm_psychro_coil_loads)
code = psychro_coil_loads_ip(m, t_in, w_in, t_out, w_out, t_condensate, out)   ! out: type(rm_psychro_coil_loads)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `m` (kg/s), `t_in`, `w_in`, `t_out`, `w_out`, `t_condensate` (degC).

**Result:** `CoilLoads`: condensate flow, total, sensible, latent and sensible heat ratio. The split is a convention: the sensible part is the cooling at the outlet humidity ratio. The condensate enthalpy uses 4186 J/(kg K), a round value that is not from a read source.

**Errors:** a flow is 0 or below, a humidity ratio is below 0, or `w_out` is above `w_in`.

### `psychro_humidify_steam`

**In plain words:** The state of the air after steam is added. You give the specific enthalpy of the steam in the reference state of the crate (liquid water at 0 degC is 0); the crate has no steam table.

**Call:**
```fortran
code = psychro_humidify_steam_si(m, t_in, w_in, steam_flow, steam_enthalpy, pressure, out)   ! out: type(rm_psychro_process_state)
code = psychro_humidify_steam_ip(m, t_in, w_in, steam_flow, steam_enthalpy, pressure, out)   ! out: type(rm_psychro_process_state)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `m`, `steam_flow` (kg/s), `t_in` (degC), `w_in` (kg/kg), `steam_enthalpy` (J/kg), `pressure` (Pa).

**Result:** A `ProcessState` with temperature, humidity ratio, enthalpy and relative humidity.

**Errors:** `m` is 0 or below, the steam flow or humidity ratio is below 0, or a number is not finite.

### `psychro_humidify_adiabatic`

**In plain words:** The state after a spray or pad humidifier or a direct evaporative cooler. The wet-bulb temperature stays constant.

**Call:**
```fortran
code = psychro_humidify_adiabatic_si(t_in, w_in, effectiveness, pressure, out)   ! out: type(rm_psychro_process_state)
code = psychro_humidify_adiabatic_ip(t_in, w_in, effectiveness, pressure, out)   ! out: type(rm_psychro_process_state)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `t_in` (degC), `w_in` (kg/kg), `effectiveness` (0 to 1), `pressure` (Pa).

**Result:** A `ProcessState`; `t_out = t_in - effectiveness (t_in - t_wb)`.

**Errors:** the effectiveness is outside 0 to 1, or the humidity ratio is below 0.

### `psychro_coil_bypass`

**In plain words:** The air state after a coil with a bypass factor: a share of the air passes the coil unchanged, the rest leaves saturated at the apparatus dew point. Textbooks often define the factor with temperatures, and then the values differ a little.

**Call:**
```fortran
code = psychro_coil_bypass_si(t_in, w_in, t_apparatus_dew_point, bypass_factor, pressure, out)   ! out: type(rm_psychro_process_state)
code = psychro_coil_bypass_ip(t_in, w_in, t_apparatus_dew_point, bypass_factor, pressure, out)   ! out: type(rm_psychro_process_state)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `t_in` (degC), `w_in` (kg/kg), `t_apparatus_dew_point` (degC), `bypass_factor` (0 to 1), `pressure` (Pa).

**Result:** A `ProcessState`. Factor 1 gives the inlet air; factor 0 gives the saturated air.

**Errors:** the bypass factor is outside 0 to 1, or the humidity ratio is below 0.

### `psychro_bypass_factor_of`

**In plain words:** The bypass factor from enthalpies: `(h_out - h_adp) / (h_in - h_adp)`.

**Call:**
```fortran
code = psychro_bypass_factor_of_si(h_in, h_out, h_adp, out)   ! out: real(c_double)
code = psychro_bypass_factor_of_ip(h_in, h_out, h_adp, out)   ! out: real(c_double)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `h_in`, `h_out`, `h_adp` (J/kg of dry air).

**Result:** The factor, without a unit.

**Errors:** `h_in` equals `h_adp`.

### `psychro_dry_air_mass_flow`

**In plain words:** Turns a volume flow of moist air into a flow of dry air: `volume_flow / v`.

**Call:**
```fortran
code = psychro_dry_air_mass_flow_si(volume_flow, t, w, pressure, out)   ! out: real(c_double)
code = psychro_dry_air_mass_flow_ip(volume_flow, t, w, pressure, out)   ! out: real(c_double)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `volume_flow` (m3/s, above 0), `t` (degC), `w` (kg/kg), `pressure` (Pa).

**Result:** The dry-air flow, in kg/s.

**Errors:** the volume flow is 0 or below, the humidity ratio is below 0, or the pressure is 0 or below.


<!-- comfort-functions:begin (python3 -I tools/gen_comfort_pages.py) -->

## Comfort and air process functions

This language has the 44 comfort and air process functions of the C library. Each function takes numbers and returns a status code. The result is an output argument. A name with `_f32` takes 32-bit numbers. A name with `_si` or `_ip` is a process in SI or IP units.

| Function | What it does |
|---|---|
| `psychro_heat_index_f` | t_f in degF, rel_hum a fraction; result degF. |
| `psychro_heat_index_c` | t_c in degC, rel_hum a fraction; result degC. |
| `psychro_heat_index_f_or_air` | as heat_index_f; the air temperature outside the fit. |
| `psychro_heat_index_c_or_air` | as heat_index_c; the air temperature outside the fit. |
| `psychro_wind_chill_f` | t_f in degF, v_mph in mph; result degF. |
| `psychro_wind_chill_c` | t_c in degC, v_kmh in km/h; result degC. |
| `psychro_wind_chill_f_or_air` | as wind_chill_f; the air temperature outside the range. |
| `psychro_wind_chill_c_or_air` | as wind_chill_c; the air temperature outside the range. |
| `psychro_humidex` | t_c and dew_point_c in degC; result humidex number. |
| `psychro_humidex_from_rh` | t_c in degC, rel_hum a fraction; result humidex number. |
| `psychro_heat_index_in_fitted_range` | 1 inside the fitted range (t_f degF), else 0; NaN gives 0. |
| `psychro_humidex_band` | Humidex band code 0 to 4. |
| `psychro_heat_index_f_f32` | t_f in degF, rel_hum a fraction; result degF. |
| `psychro_heat_index_c_f32` | t_c in degC, rel_hum a fraction; result degC. |
| `psychro_heat_index_f_or_air_f32` | as heat_index_f; the air temperature outside the fit. |
| `psychro_heat_index_c_or_air_f32` | as heat_index_c; the air temperature outside the fit. |
| `psychro_wind_chill_f_f32` | t_f in degF, v_mph in mph; result degF. |
| `psychro_wind_chill_c_f32` | t_c in degC, v_kmh in km/h; result degC. |
| `psychro_wind_chill_f_or_air_f32` | as wind_chill_f; the air temperature outside the range. |
| `psychro_wind_chill_c_or_air_f32` | as wind_chill_c; the air temperature outside the range. |
| `psychro_humidex_f32` | t_c and dew_point_c in degC; result humidex number. |
| `psychro_humidex_from_rh_f32` | t_c in degC, rel_hum a fraction; result humidex number. |
| `psychro_heat_index_in_fitted_range_f32` | 1 inside the fitted range (t_f degF), else 0; NaN gives 0. |
| `psychro_humidex_band_f32` | Humidex band code 0 to 4. |
| `psychro_mix_streams_si` | Mix two streams; flows per dry air. |
| `psychro_mix_fraction_for_temperature_si` | Fraction of stream 1 for a target temperature. |
| `psychro_mix_fraction_for_humidity_si` | Fraction of stream 1 for a target humidity ratio. |
| `psychro_sensible_heat_si` | Sensible heat of a stream with no condensate. |
| `psychro_coil_loads_si` | Loads of a cooling and dehumidifying coil. |
| `psychro_humidify_steam_si` | Add steam to a stream. |
| `psychro_humidify_adiabatic_si` | Spray or pad humidifier. |
| `psychro_coil_bypass_si` | Coil with a bypass factor. |
| `psychro_bypass_factor_of_si` | Bypass factor from enthalpies. |
| `psychro_dry_air_mass_flow_si` | Dry-air mass flow from a volume flow. |
| `psychro_mix_streams_ip` | Mix two streams; flows per dry air. |
| `psychro_mix_fraction_for_temperature_ip` | Fraction of stream 1 for a target temperature. |
| `psychro_mix_fraction_for_humidity_ip` | Fraction of stream 1 for a target humidity ratio. |
| `psychro_sensible_heat_ip` | Sensible heat of a stream with no condensate. |
| `psychro_coil_loads_ip` | Loads of a cooling and dehumidifying coil. |
| `psychro_humidify_steam_ip` | Add steam to a stream. |
| `psychro_humidify_adiabatic_ip` | Spray or pad humidifier. |
| `psychro_coil_bypass_ip` | Coil with a bypass factor. |
| `psychro_bypass_factor_of_ip` | Bypass factor from enthalpies. |
| `psychro_dry_air_mass_flow_ip` | Dry-air mass flow from a volume flow. |

<!-- comfort-functions:end -->

## Comfort and air process functions with an uncertainty

The module `ricemath_psychro_comfort_uncertain` has `psychro_heat_index_f_u`, `psychro_heat_index_c_u`, `psychro_wind_chill_f_u`, `psychro_wind_chill_c_u`, `psychro_humidex_u`, `psychro_humidex_from_rh_u`, `psychro_mix_streams_si_u` and `psychro_coil_loads_si_u`. The first six also have a `_f32` form. Each input is a `rm_measured` (`value`, `std_dev`) passed by value. The inputs are independent. `fit_uncertainty` is in the unit of the result. The output is a `rm_measured_out` (`value`, `std_dev`, `note`) or a result type of such outputs. The function returns the status of the C library: 0 is success, and 6 + 256 * position is a bad standard deviation.

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
