# Comfort indices (Rust): note of task PSYCHRO-COMFORT-INDICES-RS

New module `src/comfort.rs` (`ricemath_psychro::comfort`). `no_std`, no allocation, `libm` through the crate's `math` module, the crate `Error`. Relative humidity is a fraction (0 to 1), as in `si`; it is converted to percent inside the heat-index formulas. No present function changed.

## Signatures (later tasks for other languages read these)

All in `ricemath_psychro::comfort`, `f64`, return `Result<f64, Error>` unless noted.

| Function | Units | Valid range |
|---|---|---|
| `heat_index_f(t_f, rel_hum)` | degF | `t_f >= 80`, `rel_hum` 0.4 to 1 |
| `heat_index_c(t_c, rel_hum)` | degC, Celsius coefficients | `t_c` at 80 degF (26.67) or more, `rel_hum` 0.4 to 1 |
| `heat_index_f_or_air`, `heat_index_c_or_air` | as above | any finite `t`, `rel_hum` 0 to 1; the air temperature outside the fit |
| `heat_index_in_fitted_range(t_f, rel_hum) -> bool` | degF | NaN gives `false` |
| `wind_chill_f(t_f, v_mph)` | degF, mph | `t_f <= 50`, `v_mph > 3` |
| `wind_chill_c(t_c, v_kmh)` | degC, km/h | the same range after exact conversion (1 mph = 1.609344 km/h) |
| `wind_chill_f_or_air`, `wind_chill_c_or_air` | as above | the air temperature outside the range |
| `humidex(t_c, dew_point_c)` | degC | dew point above -273.15 and not above `t_c` |
| `humidex_from_rh(t_c, rel_hum)` | degC, fraction | the dew point of `si::t_dew_point_from_rel_hum` |
| `humidex_band(h) -> HumidexBand` | | `Under20`, `From20To29`, `From30To39`, `From40To45`, `Over45`; NaN gives `Under20` |
| `heat_index_f_u`, `heat_index_c_u`, `wind_chill_f_u`, `wind_chill_c_u`, `humidex_u`, `humidex_from_rh_u` | `(Measured<T>, Measured<T>, fit_uncertainty: f64) -> Result<Uncertain<T>, UncertainError>` | `T` is `f32` or `f64`; `fit_uncertainty` 0 for none |
| `comfort::single::*` | `f32` forms of the plain functions, `_or_air`, `humidex_band` and `heat_index_in_fitted_range` | computed in `f64`, rounded once |

Errors: `non_finite` for NaN or infinity; `out_of_range` outside a range (the `input` names the argument); `inconsistent_inputs` for a dew point above the air temperature.

## Measured accuracy

`tests/comfort.rs` compares 200 points of each plain function and 50 points of each `_u` form with `tests/fixtures/comfort/comfort.tsv` (made by `tools/oracle/gen_comfort.py`: exact `fractions` for the degF polynomial, mpmath at 50 digits for the rest; no code shared with the crate). Plain values agree to 1e-9 relative; standard deviations to 1e-8 relative. The degF and degC heat-index forms agree within 1e-6 K on a grid over the fitted range (the published degC coefficients are rounded). The `_u` form of `humidex_from_rh` has no oracle row: its test compares with central finite differences (1e-5 relative); the slope of the saturation pressure comes from `si::sat_vap_pres_u` with a standard deviation of 1e-3, exact to about 1e-12 relative.

The fit error of the Weather Service (1.3 degF) is a possible value of `fit_uncertainty`; the source does not say it is a standard deviation.

## Sources (read: via, the task text of PSYCHRO-COMFORT-INDICES-RS, pages read on 2026-12-24)

* US National Weather Service, https://www.weather.gov/ama/heatindex: heat-index equation in degF and the 1.3 degF fit error.
* Wikipedia, article "Heat index": fitted range and the degC coefficients.
* US National Weather Service, https://www.weather.gov/safety/cold-wind-chill-chart: wind-chill equation.
* Wikipedia, article "Humidex" (Masterton and Richardson 1979): the equation and the bands.

The task text is the only reader of these pages; no locator beyond the page names is claimed. The check values of the task text (for example heat index (90 degF, 85 %) = 117.4700859) are reproduced by the generator.

## Drafts in docs/sverif/proposed

None of the three drafts (`calc_from_hum_ratio`, `moist_air_density_from_rel_hum`, `moist_air_enthalpy_from_rel_hum`) names a job of this task, so none was moved and none was built.

## Spec files

`spec/psychro/` holds the 45 PsychroLib functions and is made by `specgen.py` with a checker built for them. No spec file was added for the comfort functions; the sources above, the module text of `src/comfort.rs` and the fixture header stand in for it. Open: a later task can extend `specgen.py`.

## Left out, with the reason

* Adjustments of the Weather Service for low and very high humidity, and its simple formula under 80 degF (https://www.wpc.ncep.noaa.gov/html/heatindex_equation.shtml): that page was not read (it refused the request). Open: add them only from a copy in `docs/sources/`.
* Canadian metric wind-chill coefficients: not written from memory.
* `_u` forms for `*_or_air`: the result is piecewise (the air temperature has the input's own uncertainty outside the fit), so a first-order rule would hide the seam. Use the `_u` form of the plain function.
* `_propagate` forms (correlated inputs): the inputs of a weather station are independent; not built.
* `f32` `_u` forms: the `_u` forms are generic over `f32` and `f64` already.
* `capi/` and the language folders: the next tasks.

## Languages that have these functions now (task PSYCHRO-COMFORT-AND-PROCESSES-C-BINDINGS)

C only (`capi/generated/ricemath_psychro_comfort.h`, plain and `f32` forms; no `_u` forms). C#, Java, Python, Perl, MATLAB/Octave, R, Fortran, COBOL and the XLL do not have them yet.

## Languages (task PSYCHRO-COMFORT-AND-PROCESSES-NATIVE-PORTS)

Go (`go/comfort.go`, plain and 32-bit forms), Ada (`ada/src/ricemath_psychro-comfort.ads`, plain forms) and the wasm module (`psy_comfort_call`, 12 functions, plain and 32-bit forms) have the plain functions now. Not yet: `_u` forms in Go, Ada and wasm; the JavaScript loader table; the Excel add-in (reason on `docs/excel.md`).
