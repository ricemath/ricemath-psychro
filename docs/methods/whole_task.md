# Methods of the whole-task functions (src/whole_task.rs)

Units are SI only: degC, Pa, kg, m, J. The module has no formula of its own.

## air_state

**Calculates:** the whole state of moist air (thirteen fields in one record) from the dry-bulb
temperature, one second value (relative humidity, dew point or wet bulb) and the pressure.

**Equation:** none of its own. Each field is the result of a public function of `si`.

**Steps in the code:**
1. Call `si::calc_from_rel_hum`, `si::calc_from_t_dew_point` or `si::calc_from_t_wet_bulb`
   for the second value that was given. This gives the humidity ratio, wet bulb, dew point,
   relative humidity, vapour pressure, enthalpy, volume and degree of saturation.
2. Call `si::specific_hum_from_hum_ratio` with the humidity ratio.
3. Call `si::vapor_pressure_deficit` with the dry bulb, the humidity ratio and the pressure.
4. Call `si::moist_air_density` with the dry bulb, the humidity ratio and the pressure.

**Range and errors:** those of the called functions, returned without change; the error names
the input. Two common mistakes: 50 in place of 0.5 for the relative humidity, and kPa in place
of Pa for the pressure.

**Source:** derived in this repository (a composition of the functions above). No new
source was read.

## air_state_u

The same, with a standard deviation for each field. The eight fields of `MoistAirU` come from
the `calc_from_*_u` form. Specific humidity, vapour pressure deficit and density depend on the
same three inputs, so their gradient is taken with respect to the three original inputs with
the derivative engine of `src/uncertain.rs` (the `_u` form of those functions is not called
with the humidity ratio as an independent input).
