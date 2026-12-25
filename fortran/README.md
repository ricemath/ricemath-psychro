# Fortran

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
