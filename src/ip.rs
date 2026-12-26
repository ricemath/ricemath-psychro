//! The IP (inch-pound) functions: degF, psi, lb, ft, Btu.
//!
//! Temperatures are in degrees Fahrenheit (degF), pressures in pounds per square inch (psi),
//! humidity ratios in lb of water per lb of dry air, enthalpies in Btu/lb of dry air, volumes in
//! ft3/lb of dry air, densities in lb/ft3 and altitudes in feet.
//!
//! Every function returns `Result<f64, Error>` (the `calc_from_*` functions return
//! `Result<MoistAir, Error>`). The same names exist in the sibling module; the two modules differ
//! only in units and in the rounded constants of each unit system.

use crate::error::Error;
use crate::system::{IP as SYSTEM, MoistAir};

/// All main properties from dry-bulb temperature, relative humidity and pressure.
///
/// Gives you the whole moist-air state in one call, when you know the temperature, the relative
/// humidity and the pressure. Use it when you need many properties at once.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// Calculated dew-point and wet-bulb temperatures meet a solver tolerance of 1e-9 K
/// (1.8e-9 degF). The calculation always terminates.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degF. Valid from -148 to 392.
/// * `rel_hum`: Relative humidity, fraction, in 1. Valid from 0 to 1.
/// * `pressure`: Total (atmospheric) pressure, in psi. The source states no range. Tested from
///   0.145 to 145. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// A [`MoistAir`] state with the fields `hum_ratio` (lb/lb), `t_wet_bulb` (degF),
/// `t_dew_point` (degF), `vap_pres` (psi), `moist_air_enthalpy` (Btu/lb), `moist_air_volume`
/// (ft3/lb), `degree_of_saturation` (1). The field `rel_hum` holds the input value.
///
/// # Usage
///
/// Use when you know relative humidity and need several properties at once; for one property call
/// its own function. With a dew point or wet bulb instead, use the sibling `calc_from_*`.
/// Inputs: `t_dry_bulb` in degF (-148 to 392), `rel_hum` from 0 to 1, `pressure` in psi (above 0).
/// Common mistakes: passing percent (50) for the fraction (0.5), or pressure in inHg or Pa.
/// Use [`crate::ip32`] only for `f32` data: it rounds the f64 result once, so it is less precise.
///
/// # Errors
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if `rel_hum` is outside 0 to 1, `pressure` is zero or below, `t_dry_bulb` is
///   outside -148 to 392, or the air is so dry that the dew point would be below -148;
/// * `inconsistent_inputs` if the vapour pressure is not below `pressure`;
/// * `no_convergence` if a solver misses its tolerance within the capped iterations.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::calc_from_rel_hum;
///
/// let state = calc_from_rel_hum(77.0, 0.5, 14.696)?;
/// assert!(state.t_dew_point < state.t_wet_bulb && state.t_wet_bulb < 77.0);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// It calls [`hum_ratio_from_rel_hum`], [`t_wet_bulb_from_hum_ratio`],
/// [`t_dew_point_from_hum_ratio`], [`moist_air_enthalpy`], [`moist_air_volume`] and
/// [`degree_of_saturation`]. The other two entry points are [`calc_from_t_dew_point`] and
/// [`calc_from_t_wet_bulb`].
///
/// # See also
///
/// * [`calc_from_t_dew_point`]: the same state from a dew point.
/// * [`calc_from_t_wet_bulb`]: the same state from a wet bulb.
/// * [`hum_ratio_from_rel_hum`]: only the humidity ratio.
/// * [`crate::ip32::calc_from_rel_hum`]: the `f32` form.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `CalcPsychrometricsFromRelHum` and its
///   docstring (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#calc_from_rel_hum`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function CalcPsychrometricsFromRelHum and its
///   docstring; read directly.
/// * Meyer, D. and Thevenard, D. (2019), PsychroLib: a library of psychrometric functions to
///   calculate thermodynamic properties of air; Summary (paper/paper.md of the PsychroLib
///   repository at the same commit); read directly.
pub fn calc_from_rel_hum(t_dry_bulb: f64, rel_hum: f64, pressure: f64) -> Result<MoistAir, Error> {
    SYSTEM.calc_from_rel_hum(t_dry_bulb, rel_hum, pressure)
}

/// All main properties from dry-bulb temperature, dew-point temperature and pressure.
///
/// Gives you the whole moist-air state in one call, when you know the temperature, the dew point
/// and the pressure. Use it when you need many properties at once.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// Calculated dew-point and wet-bulb temperatures meet a solver tolerance of 1e-9 K
/// (1.8e-9 degF). The calculation always terminates.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degF. Valid from -148 to 392.
/// * `t_dew_point`: Dew-point temperature, in degF. Valid from -148 to 392.
/// * `pressure`: Total (atmospheric) pressure, in psi. The source states no range. Tested from
///   0.145 to 145. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// A [`MoistAir`] state with the fields `hum_ratio` (lb/lb), `t_wet_bulb` (degF),
/// `rel_hum` (1), `vap_pres` (psi), `moist_air_enthalpy` (Btu/lb), `moist_air_volume` (ft3/lb),
/// `degree_of_saturation` (1). The field `t_dew_point` holds the input value.
///
/// # Usage
///
/// Use when you know the dew point and need several properties at once; with relative humidity or
/// a wet bulb instead, use the sibling `calc_from_*`. For one property call its own function.
/// Inputs: `t_dry_bulb` and `t_dew_point` in degF (-148 to 392), `pressure` in psi (above 0).
/// Common mistakes: temperatures in degC, or a dew point above the dry bulb.
/// Use [`crate::ip32`] only for `f32` data: it rounds the f64 result once, so it is less precise.
///
/// # Errors
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if `pressure` is zero or below, a temperature is outside -148 to 392, or the
///   air is so dry that a derived property leaves its range;
/// * `inconsistent_inputs` if `t_dew_point` is above `t_dry_bulb`, or the vapour pressure is not
///   below `pressure`;
/// * `no_convergence` if a solver misses its tolerance within the capped iterations.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::calc_from_t_dew_point;
///
/// let state = calc_from_t_dew_point(77.0, 55.0, 14.696)?;
/// assert!(state.rel_hum > 0.0 && state.rel_hum < 1.0);
/// assert!(state.t_wet_bulb > 55.0 && state.t_wet_bulb < 77.0);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// It calls [`hum_ratio_from_t_dew_point`] and then the same steps as [`calc_from_rel_hum`]. The
/// third entry point is [`calc_from_t_wet_bulb`].
///
/// # See also
///
/// * [`calc_from_rel_hum`]: the same state from relative humidity.
/// * [`calc_from_t_wet_bulb`]: the same state from a wet bulb.
/// * [`hum_ratio_from_t_dew_point`]: only the humidity ratio.
/// * [`crate::ip32::calc_from_t_dew_point`]: the `f32` form.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `CalcPsychrometricsFromTDewPoint` and its
///   docstring (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#calc_from_t_dew_point`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function CalcPsychrometricsFromTDewPoint and its
///   docstring; read directly.
/// * Meyer, D. and Thevenard, D. (2019), PsychroLib: a library of psychrometric functions to
///   calculate thermodynamic properties of air; Summary (paper/paper.md of the PsychroLib
///   repository at the same commit); read directly.
pub fn calc_from_t_dew_point(
    t_dry_bulb: f64,
    t_dew_point: f64,
    pressure: f64,
) -> Result<MoistAir, Error> {
    SYSTEM.calc_from_t_dew_point(t_dry_bulb, t_dew_point, pressure)
}

/// All main properties from dry-bulb temperature, wet-bulb temperature and pressure.
///
/// Gives you the whole moist-air state in one call, when you know the dry-bulb and wet-bulb
/// temperatures and the pressure. Use it when you need many properties at once.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// Calculated dew-point and wet-bulb temperatures meet a solver tolerance of 1e-9 K
/// (1.8e-9 degF). The calculation always terminates.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degF. Valid from -148 to 392.
/// * `t_wet_bulb`: Wet-bulb temperature, in degF. Valid from -148 to 392.
/// * `pressure`: Total (atmospheric) pressure, in psi. The source states no range. Tested from
///   0.145 to 145. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// A [`MoistAir`] state with the fields `hum_ratio` (lb/lb), `t_dew_point` (degF),
/// `rel_hum` (1), `vap_pres` (psi), `moist_air_enthalpy` (Btu/lb), `moist_air_volume` (ft3/lb),
/// `degree_of_saturation` (1). The field `t_wet_bulb` holds the input value.
///
/// # Usage
///
/// Use with psychrometer readings (dry and wet bulb) when you need several properties at once;
/// with a dew point or relative humidity instead, use the sibling `calc_from_*`.
/// Inputs: `t_dry_bulb` and `t_wet_bulb` in degF (-148 to 392), `pressure` in psi (above 0).
/// Common mistakes: swapping the two temperatures, or temperatures in degC.
/// Use [`crate::ip32`] only for `f32` data: it rounds the f64 result once, so it is less precise.
///
/// # Errors
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if `pressure` is zero or below, `t_wet_bulb` or `t_dry_bulb` is outside
///   -148 to 392, or a derived property leaves its range;
/// * `inconsistent_inputs` if `t_wet_bulb` is above `t_dry_bulb`, or the saturation pressure at
///   the wet bulb is not below `pressure`;
/// * `no_convergence` if a solver misses its tolerance within the capped iterations.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::calc_from_t_wet_bulb;
///
/// let state = calc_from_t_wet_bulb(77.0, 65.0, 14.696)?;
/// assert!(state.t_dew_point < 65.0);
/// assert!(state.rel_hum > 0.0 && state.rel_hum < 1.0);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// It calls [`hum_ratio_from_t_wet_bulb`] and then the same steps as [`calc_from_rel_hum`]. The
/// other entry points are [`calc_from_t_dew_point`] and [`calc_from_rel_hum`].
///
/// # See also
///
/// * [`calc_from_rel_hum`]: the same state from relative humidity.
/// * [`calc_from_t_dew_point`]: the same state from a dew point.
/// * [`hum_ratio_from_t_wet_bulb`]: only the humidity ratio.
/// * [`crate::ip32::calc_from_t_wet_bulb`]: the `f32` form.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `CalcPsychrometricsFromTWetBulb` and its
///   docstring (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#calc_from_t_wet_bulb`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function CalcPsychrometricsFromTWetBulb and its
///   docstring; read directly.
/// * Meyer, D. and Thevenard, D. (2019), PsychroLib: a library of psychrometric functions to
///   calculate thermodynamic properties of air; Summary (paper/paper.md of the PsychroLib
///   repository at the same commit); read directly.
pub fn calc_from_t_wet_bulb(
    t_dry_bulb: f64,
    t_wet_bulb: f64,
    pressure: f64,
) -> Result<MoistAir, Error> {
    SYSTEM.calc_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure)
}

/// Degree of saturation: humidity ratio over the humidity ratio of saturated air at the same temperature and pressure.
///
/// Tells you how full of water the air is, compared with full air at the same temperature and
/// pressure. The answer is 0 for dry air and 1 for full air.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degF. Valid from -148 to 392.
/// * `hum_ratio`: Humidity ratio, mass of water per mass of dry air, in lb/lb. Valid from 0
///   upward.
/// * `pressure`: Total (atmospheric) pressure, in psi. The source states no range. Tested from
///   0.145 to 145. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Degree of saturation, humidity ratio over saturated humidity ratio, in 1.
///
/// # Usage
///
/// Use for the ratio of humidity ratios; for the ratio of vapour pressures (relative humidity)
/// use [`rel_hum_from_hum_ratio`].
/// Inputs: `t_dry_bulb` in degF (-148 to 392), `hum_ratio` in lb/lb (0 or more), `pressure` in
/// psi (above 0). Common mistakes: humidity ratio in grains per lb, or reading the result as
/// relative humidity.
/// Use [`crate::ip32`] only for `f32` data: it rounds the f64 result once, so it is less precise.
///
/// # Errors
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if `hum_ratio` is negative, `pressure` is zero or below, `t_dry_bulb` is
///   outside -148 to 392, or the result overflows;
/// * `inconsistent_inputs` if the saturation pressure at `t_dry_bulb` is not below `pressure`.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::{degree_of_saturation, sat_hum_ratio};
///
/// let half = 0.5 * sat_hum_ratio(77.0, 14.696)?;
/// let mu = degree_of_saturation(77.0, half, 14.696)?;
/// assert!((mu - 0.5).abs() < 1e-9);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// It divides by [`sat_hum_ratio`]. Compare it with [`rel_hum_from_hum_ratio`], which uses
/// pressures. [`calc_from_rel_hum`] and its siblings return it in the `MoistAir` state. For the
/// idea behind the method, read about the [relative
/// humidity](https://en.wikipedia.org/wiki/Relative_humidity) (Wikipedia).
///
/// # See also
///
/// * [`rel_hum_from_hum_ratio`]: relative humidity, a ratio of pressures.
/// * [`sat_hum_ratio`]: the denominator of this ratio.
/// * [`crate::ip32::degree_of_saturation`]: the `f32` form.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetDegreeOfSaturation` and its docstring
///   (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2009), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#degree_of_saturation`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetDegreeOfSaturation and its
///   docstring; read directly.
/// * ASHRAE (2009), ASHRAE Handbook - Fundamentals, chapter 1 (2009); missing; not read.
pub fn degree_of_saturation(t_dry_bulb: f64, hum_ratio: f64, pressure: f64) -> Result<f64, Error> {
    SYSTEM.degree_of_saturation(t_dry_bulb, hum_ratio, pressure)
}

/// Density of dry air from dry-bulb temperature and pressure.
///
/// Tells you the mass of 1 m3 of dry air, at a temperature and a pressure. Use it to turn an air
/// flow in volume into a flow in mass.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degF. The source states no range. Tested from -148 to
///   392.
/// * `pressure`: Total (atmospheric) pressure, in psi. The source states no range. Tested from
///   0.145 to 145. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Density of dry air, in lb/ft3.
///
/// # Usage
///
/// Use for air with no water vapour; for humid air use [`moist_air_density`].
/// Inputs: `t_dry_bulb` in degF (tested -148 to 392), `pressure` in psi (above 0, tested 0.145
/// to 145). Common mistakes: gauge pressure instead of absolute, or temperature in degR.
/// Use [`crate::ip32`] only for `f32` data: it rounds the f64 result once, so it is less precise.
///
/// # Errors
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if `pressure` is zero or below, `t_dry_bulb` is at or below absolute zero,
///   or the result overflows.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::{dry_air_density, dry_air_volume};
///
/// let density = dry_air_density(77.0, 14.696)?;
/// assert!((density * dry_air_volume(77.0, 14.696)? - 1.0).abs() < 1e-9);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// It is the inverse of [`dry_air_volume`]. For humid air use [`moist_air_density`]. For the idea
/// behind the method, read about the [ideal gas law](https://en.wikipedia.org/wiki/Ideal_gas_law)
/// (Wikipedia).
///
/// # See also
///
/// * [`dry_air_volume`]: volume per mass, the reciprocal.
/// * [`moist_air_density`]: includes the water vapour.
/// * [`crate::batch::dry_air_density`]: the batch form.
/// * [`crate::ip32::dry_air_density`]: the `f32` form.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetDryAirDensity` and its docstring (read:
///   direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#dry_air_density`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetDryAirDensity and its docstring;
///   read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn dry_air_density(t_dry_bulb: f64, pressure: f64) -> Result<f64, Error> {
    SYSTEM.dry_air_density(t_dry_bulb, pressure)
}

/// Enthalpy of dry air from dry-bulb temperature.
///
/// Tells you the heat content of 1 kg of dry air at a temperature. Use it to size heating or
/// cooling.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degF. The source states no range. Tested from -148 to
///   392.
///
/// # Returns
///
/// Enthalpy of dry air, in Btu/lb.
///
/// # Usage
///
/// Use for the enthalpy of air with no water vapour; for humid air use [`moist_air_enthalpy`].
/// Input: `t_dry_bulb` in degF (tested -148 to 392). The result is in Btu/lb.
/// Common mistakes: temperature in degC, or comparing with SI enthalpy (a different zero point).
/// Use [`crate::ip32`] only for `f32` data: it rounds the f64 result once, so it is less precise.
///
/// # Errors
///
/// * `non_finite` if `t_dry_bulb` is NaN or infinite;
/// * `out_of_range` if the result overflows.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::dry_air_enthalpy;
///
/// let enthalpy = dry_air_enthalpy(77.0)?;
/// assert!((enthalpy - 0.240 * 77.0).abs() < 1e-9);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// Add the water to get the full value with [`moist_air_enthalpy`]. Dry air has no water, so the
/// humidity ratio is 0. For the idea behind the method, read about the
/// [Enthalpy](https://en.wikipedia.org/wiki/Enthalpy) (Wikipedia).
///
/// # See also
///
/// * [`moist_air_enthalpy`]: includes the water vapour.
/// * [`sat_air_enthalpy`]: enthalpy of saturated air.
/// * [`crate::ip32::dry_air_enthalpy`]: the `f32` form.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetDryAirEnthalpy` and its docstring
///   (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#dry_air_enthalpy`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetDryAirEnthalpy and its docstring;
///   read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn dry_air_enthalpy(t_dry_bulb: f64) -> Result<f64, Error> {
    SYSTEM.dry_air_enthalpy(t_dry_bulb)
}

/// Specific volume of dry air from dry-bulb temperature and pressure.
///
/// Tells you how much space 1 kg of dry air takes, at a temperature and a pressure. Use it to
/// size fans and ducts.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degF. The source states no range. Tested from -148 to
///   392.
/// * `pressure`: Total (atmospheric) pressure, in psi. The source states no range. Tested from
///   0.145 to 145. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Specific volume of dry air, in ft3/lb.
///
/// # Usage
///
/// Use for air with no water vapour; for humid air use [`moist_air_volume`].
/// Inputs: `t_dry_bulb` in degF (tested -148 to 392), `pressure` in psi (above 0, tested 0.145
/// to 145). Common mistakes: gauge pressure instead of absolute, or temperature in degR.
/// Use [`crate::ip32`] only for `f32` data: it rounds the f64 result once, so it is less precise.
///
/// # Errors
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if `pressure` is zero or below, `t_dry_bulb` is at or below absolute zero,
///   or the result overflows.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::{dry_air_density, dry_air_volume};
///
/// let volume = dry_air_volume(77.0, 14.696)?;
/// assert!((volume * dry_air_density(77.0, 14.696)? - 1.0).abs() < 1e-9);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// Its inverse is [`dry_air_density`]. For humid air use [`moist_air_volume`], which adds the
/// effect of the water. For the idea behind the method, read about the [ideal gas
/// law](https://en.wikipedia.org/wiki/Ideal_gas_law) (Wikipedia).
///
/// # See also
///
/// * [`dry_air_density`]: mass per volume, the reciprocal.
/// * [`moist_air_volume`]: includes the water vapour.
/// * [`crate::ip32::dry_air_volume`]: the `f32` form.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetDryAirVolume` and its docstring (read:
///   direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#dry_air_volume`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetDryAirVolume and its docstring; read
///   directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn dry_air_volume(t_dry_bulb: f64, pressure: f64) -> Result<f64, Error> {
    SYSTEM.dry_air_volume(t_dry_bulb, pressure)
}

/// Humidity ratio from moist-air enthalpy and dry-bulb temperature.
///
/// Tells you the humidity ratio when you know the heat content and the air temperature. Use it to
/// undo a moist-air enthalpy calculation.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// # Arguments
///
/// * `enthalpy`: Enthalpy of moist air per mass of dry air, in Btu/lb. The source states no
///   range. Tested from -15 to 1010.
/// * `t_dry_bulb`: Dry-bulb temperature, in degF. The source states no range. Tested from -148 to
///   392.
///
/// # Returns
///
/// Humidity ratio, mass of water per mass of dry air, in lb/lb.
///
/// # Usage
///
/// Use when enthalpy and dry bulb are known; to find the temperature from enthalpy and humidity
/// ratio use [`t_dry_bulb_from_enthalpy_and_hum_ratio`].
/// Inputs: `enthalpy` in Btu/lb of dry air (tested -15 to 1010), `t_dry_bulb` in degF (tested
/// -148 to 392). Common mistakes: swapping the arguments, or using SI enthalpy. An enthalpy
/// below that of dry air is not an error: the result is the floor 1e-7.
/// Use [`crate::ip32`] only for `f32` data: it rounds the f64 result once, so it is less precise.
///
/// # Errors
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if `t_dry_bulb` is so far below the tested range that the vapour enthalpy is
///   zero or below, or the result overflows.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::{hum_ratio_from_enthalpy_and_t_dry_bulb, moist_air_enthalpy};
///
/// let enthalpy = moist_air_enthalpy(77.0, 0.01)?;
/// let hum_ratio = hum_ratio_from_enthalpy_and_t_dry_bulb(enthalpy, 77.0)?;
/// assert!((hum_ratio - 0.01).abs() < 1e-9);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// It is the reverse of [`moist_air_enthalpy`] for the humidity ratio. The sibling
/// [`t_dry_bulb_from_enthalpy_and_hum_ratio`] solves for the temperature.
///
/// # See also
///
/// * [`moist_air_enthalpy`]: the inverse, enthalpy from humidity ratio.
/// * [`t_dry_bulb_from_enthalpy_and_hum_ratio`]: solves the same relation for temperature.
/// * [`crate::ip32::hum_ratio_from_enthalpy_and_t_dry_bulb`]: the `f32` form.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetHumRatioFromEnthalpyAndTDryBulb` and
///   its docstring (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#hum_ratio_from_enthalpy_and_t_dry_bulb`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetHumRatioFromEnthalpyAndTDryBulb and
///   its docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn hum_ratio_from_enthalpy_and_t_dry_bulb(
    enthalpy: f64,
    t_dry_bulb: f64,
) -> Result<f64, Error> {
    SYSTEM.hum_ratio_from_enthalpy_and_t_dry_bulb(enthalpy, t_dry_bulb)
}

/// Humidity ratio from dry-bulb temperature, relative humidity and pressure.
///
/// Tells you how many kg of water the air holds for each kg of dry air, when you know the
/// temperature, the relative humidity and the pressure. Use it when a sensor gives relative
/// humidity.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degF. Valid from -148 to 392.
/// * `rel_hum`: Relative humidity, fraction, in 1. Valid from 0 to 1.
/// * `pressure`: Total (atmospheric) pressure, in psi. The source states no range. Tested from
///   0.145 to 145. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Humidity ratio, mass of water per mass of dry air, in lb/lb.
///
/// # Usage
///
/// Use when relative humidity is known; with a dew point use [`hum_ratio_from_t_dew_point`],
/// with a wet bulb use [`hum_ratio_from_t_wet_bulb`].
/// Inputs: `t_dry_bulb` in degF (-148 to 392), `rel_hum` from 0 to 1, `pressure` in psi (above 0).
/// Common mistakes: passing percent for the fraction, or pressure in inHg or Pa.
/// Use [`crate::ip32`] only for `f32` data: it rounds the f64 result once, so it is less precise.
///
/// # Errors
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if `rel_hum` is outside 0 to 1, `pressure` is zero or below, or `t_dry_bulb`
///   is outside -148 to 392, or the humidity ratio overflows;
/// * `inconsistent_inputs` if the vapour pressure is not below `pressure`.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::{hum_ratio_from_rel_hum, rel_hum_from_hum_ratio};
///
/// let hum_ratio = hum_ratio_from_rel_hum(77.0, 0.5, 14.696)?;
/// assert!((rel_hum_from_hum_ratio(77.0, hum_ratio, 14.696)? - 0.5).abs() < 1e-9);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// It chains [`vap_pres_from_rel_hum`] and [`hum_ratio_from_vap_pres`]. Reverse it with
/// [`rel_hum_from_hum_ratio`]. The result feeds [`moist_air_enthalpy`], [`moist_air_volume`] and
/// [`t_wet_bulb_from_hum_ratio`].
///
/// # See also
///
/// * [`rel_hum_from_hum_ratio`]: the inverse.
/// * [`hum_ratio_from_t_dew_point`]: from a dew point.
/// * [`hum_ratio_from_t_wet_bulb`]: from a wet bulb.
/// * [`crate::ip32::hum_ratio_from_rel_hum`]: the `f32` form.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetHumRatioFromRelHum` and its docstring
///   (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#hum_ratio_from_rel_hum`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetHumRatioFromRelHum and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn hum_ratio_from_rel_hum(t_dry_bulb: f64, rel_hum: f64, pressure: f64) -> Result<f64, Error> {
    SYSTEM.hum_ratio_from_rel_hum(t_dry_bulb, rel_hum, pressure)
}

/// Humidity ratio from specific humidity.
///
/// Changes a specific humidity into a humidity ratio. Use it when your data counts water per kg
/// of moist air.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// # Arguments
///
/// * `specific_hum`: Specific humidity, mass of water per mass of moist air, in lb/lb. Valid from
///   0 to 1 (the upper limit is excluded).
///
/// # Returns
///
/// Humidity ratio, mass of water per mass of dry air, in lb/lb.
///
/// # Usage
///
/// Use to convert specific humidity (water per mass of moist air) to humidity ratio (per mass of
/// dry air), which the other functions take.
/// Input: `specific_hum` in lb/lb, 0 or more and below 1.
/// Common mistakes: passing a humidity ratio, or grains per lb.
/// Use [`crate::ip32`] only for `f32` data: it rounds the f64 result once, so it is less precise.
///
/// # Errors
///
/// * `non_finite` if `specific_hum` is NaN or infinite;
/// * `out_of_range` if `specific_hum` is negative, or 1 or more.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::hum_ratio_from_specific_hum;
///
/// let hum_ratio = hum_ratio_from_specific_hum(0.01)?;
/// assert!((hum_ratio - 0.01 / 0.99).abs() < 1e-12);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// It is the reverse of [`specific_hum_from_hum_ratio`]. Its result feeds functions such as
/// [`moist_air_enthalpy`] and [`t_wet_bulb_from_hum_ratio`]. For the idea behind the method, read
/// about the [specific humidity](https://en.wikipedia.org/wiki/Specific_humidity) (Wikipedia).
///
/// # See also
///
/// * [`specific_hum_from_hum_ratio`]: the inverse.
/// * [`hum_ratio_from_vap_pres`]: from a vapour pressure.
/// * [`crate::ip32::hum_ratio_from_specific_hum`]: the `f32` form.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetHumRatioFromSpecificHum` and its
///   docstring (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#hum_ratio_from_specific_hum`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetHumRatioFromSpecificHum and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn hum_ratio_from_specific_hum(specific_hum: f64) -> Result<f64, Error> {
    crate::system::System::hum_ratio_from_specific_hum(specific_hum)
}

/// Humidity ratio from dew-point temperature and pressure.
///
/// Tells you the humidity ratio of the air when you know its dew point and the pressure. Use it
/// when a dew-point sensor is your source.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// # Arguments
///
/// * `t_dew_point`: Dew-point temperature, in degF. Valid from -148 to 392.
/// * `pressure`: Total (atmospheric) pressure, in psi. The source states no range. Tested from
///   0.145 to 145. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Humidity ratio, mass of water per mass of dry air, in lb/lb.
///
/// # Usage
///
/// Use when the dew point is known; with relative humidity use [`hum_ratio_from_rel_hum`].
/// Inputs: `t_dew_point` in degF (-148 to 392), `pressure` in psi (above 0).
/// Common mistakes: passing the dry-bulb temperature (that gives saturated air), or degC.
/// Use [`crate::ip32`] only for `f32` data: it rounds the f64 result once, so it is less precise.
///
/// # Errors
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if `pressure` is zero or below, `t_dew_point` is outside -148 to 392, or the
///   humidity ratio overflows;
/// * `inconsistent_inputs` if the saturation pressure at the dew point is not below `pressure`.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::{hum_ratio_from_t_dew_point, t_dew_point_from_hum_ratio};
///
/// let hum_ratio = hum_ratio_from_t_dew_point(55.0, 14.696)?;
/// let t_dew_point = t_dew_point_from_hum_ratio(77.0, hum_ratio, 14.696)?;
/// assert!((t_dew_point - 55.0).abs() < 1e-6);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// It chains [`vap_pres_from_t_dew_point`] and [`hum_ratio_from_vap_pres`]. The reverse is
/// [`t_dew_point_from_hum_ratio`]. For the idea behind the method, read about the [dew
/// point](https://en.wikipedia.org/wiki/Dew_point) (Wikipedia).
///
/// # See also
///
/// * [`t_dew_point_from_hum_ratio`]: the inverse.
/// * [`hum_ratio_from_rel_hum`]: from relative humidity.
/// * [`hum_ratio_from_t_wet_bulb`]: from a wet bulb.
/// * [`crate::ip32::hum_ratio_from_t_dew_point`]: the `f32` form.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetHumRatioFromTDewPoint` and its
///   docstring (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#hum_ratio_from_t_dew_point`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetHumRatioFromTDewPoint and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn hum_ratio_from_t_dew_point(t_dew_point: f64, pressure: f64) -> Result<f64, Error> {
    SYSTEM.hum_ratio_from_t_dew_point(t_dew_point, pressure)
}

/// Humidity ratio from dry-bulb and wet-bulb temperatures and pressure.
///
/// Tells you the humidity ratio when you know the dry-bulb and wet-bulb temperatures and the
/// pressure. Use it when you have a wet-bulb thermometer.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degF. The source states no range. Tested from -148 to
///   392.
/// * `t_wet_bulb`: Wet-bulb temperature, in degF. Valid from -148 to 392.
/// * `pressure`: Total (atmospheric) pressure, in psi. The source states no range. Tested from
///   0.145 to 145. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Humidity ratio, mass of water per mass of dry air, in lb/lb.
///
/// # Usage
///
/// Use with psychrometer readings; with a dew point use [`hum_ratio_from_t_dew_point`].
/// Inputs: `t_dry_bulb` in degF (tested -148 to 392), `t_wet_bulb` in degF (-148 to 392),
/// `pressure` in psi (above 0). Common mistakes: swapping the two temperatures, or degC.
/// A wet bulb too low for the dry bulb is not an error: the result is the floor 1e-7.
/// Use [`crate::ip32`] only for `f32` data: it rounds the f64 result once, so it is less precise.
///
/// # Errors
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if `pressure` is zero or below, `t_wet_bulb` is outside -148 to 392, or an
///   extreme `t_dry_bulb` breaks the wet-bulb equation;
/// * `inconsistent_inputs` if `t_wet_bulb` is above `t_dry_bulb`, or the saturation pressure at
///   the wet bulb is not below `pressure`.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::{hum_ratio_from_t_wet_bulb, t_wet_bulb_from_hum_ratio};
///
/// let hum_ratio = hum_ratio_from_t_wet_bulb(77.0, 65.0, 14.696)?;
/// let t_wet_bulb = t_wet_bulb_from_hum_ratio(77.0, hum_ratio, 14.696)?;
/// assert!((t_wet_bulb - 65.0).abs() < 1e-6);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// This is the direct way from a wet bulb to a humidity ratio. The reverse needs a search: see
/// [`t_wet_bulb_from_hum_ratio`]. It uses [`sat_vap_pres`] at the wet bulb.
/// [`calc_from_t_wet_bulb`] gives the full state from the same inputs. For the idea behind the
/// method, read about the [wet-bulb
/// thermometer](https://en.wikipedia.org/wiki/Wet-bulb_temperature) (Wikipedia).
///
/// # See also
///
/// * [`t_wet_bulb_from_hum_ratio`]: the inverse.
/// * [`hum_ratio_from_t_dew_point`]: from a dew point.
/// * [`hum_ratio_from_rel_hum`]: from relative humidity.
/// * [`crate::ip32::hum_ratio_from_t_wet_bulb`]: the `f32` form.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetHumRatioFromTWetBulb` and its docstring
///   (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#hum_ratio_from_t_wet_bulb`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetHumRatioFromTWetBulb and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn hum_ratio_from_t_wet_bulb(
    t_dry_bulb: f64,
    t_wet_bulb: f64,
    pressure: f64,
) -> Result<f64, Error> {
    SYSTEM.hum_ratio_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure)
}

/// Humidity ratio from vapour pressure and total pressure.
///
/// Tells you how many kg of water the air holds for each kg of dry air, when you know the vapour
/// pressure. Use it to move from a pressure view to a mass view.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// # Arguments
///
/// * `vap_pres`: Partial pressure of water vapour in moist air, in psi. Valid from 0 upward.
/// * `pressure`: Total (atmospheric) pressure, in psi. The source states no range. Tested from
///   0.145 to 145. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Humidity ratio, mass of water per mass of dry air, in lb/lb.
///
/// # Usage
///
/// Use when the partial pressure of water vapour is known; with relative humidity use
/// [`hum_ratio_from_rel_hum`].
/// Inputs: `vap_pres` in psi (0 or more, below `pressure`), `pressure` in psi (above 0).
/// Common mistakes: swapping the two pressures, or one of them in inHg or Pa.
/// Use [`crate::ip32`] only for `f32` data: it rounds the f64 result once, so it is less precise.
///
/// # Errors
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if `vap_pres` is negative, `pressure` is zero or below, or the result
///   overflows;
/// * `inconsistent_inputs` if `vap_pres` is not below `pressure`.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::{hum_ratio_from_vap_pres, vap_pres_from_hum_ratio};
///
/// let hum_ratio = hum_ratio_from_vap_pres(0.23, 14.696)?;
/// assert!((vap_pres_from_hum_ratio(hum_ratio, 14.696)? - 0.23).abs() < 1e-9);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// It is the reverse of [`vap_pres_from_hum_ratio`]. The humidity functions that start from a
/// temperature, such as [`hum_ratio_from_rel_hum`] and [`hum_ratio_from_t_dew_point`], call this
/// step. For the idea behind the method, read about the [humidity
/// ratio](https://en.wikipedia.org/wiki/Mixing_ratio) (Wikipedia).
///
/// # See also
///
/// * [`vap_pres_from_hum_ratio`]: the inverse.
/// * [`hum_ratio_from_rel_hum`]: from relative humidity.
/// * [`crate::batch::hum_ratio_from_vap_pres`]: the batch form.
/// * [`crate::ip32::hum_ratio_from_vap_pres`]: the `f32` form.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetHumRatioFromVapPres` and its docstring
///   (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#hum_ratio_from_vap_pres`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetHumRatioFromVapPres and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn hum_ratio_from_vap_pres(vap_pres: f64, pressure: f64) -> Result<f64, Error> {
    crate::system::System::hum_ratio_from_vap_pres(vap_pres, pressure)
}

/// Density of moist air: mass of dry air plus water per volume.
///
/// Tells you the mass of 1 m3 of moist air, water included. Use it to turn an air flow in volume
/// into a flow in mass.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degF. The source states no range. Tested from -148 to
///   392.
/// * `hum_ratio`: Humidity ratio, mass of water per mass of dry air, in lb/lb. Valid from 0
///   upward.
/// * `pressure`: Total (atmospheric) pressure, in psi. The source states no range. Tested from
///   0.145 to 145. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Density of moist air (mass of dry air plus water per volume), in lb/ft3.
///
/// # Usage
///
/// Use for the mass of humid air per volume; for volume per mass of dry air use
/// [`moist_air_volume`]. Inputs: `t_dry_bulb` in degF (tested -148 to 392), `hum_ratio` in
/// lb/lb (0 or more), `pressure` in psi (above 0, tested 0.145 to 145).
/// Common mistakes: taking it as the reciprocal of [`moist_air_volume`], or gauge pressure.
/// Use [`crate::ip32`] only for `f32` data: it rounds the f64 result once, so it is less precise.
///
/// # Errors
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if `hum_ratio` is negative, `pressure` is zero or below, `t_dry_bulb` is at
///   or below absolute zero, or the result overflows.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::{moist_air_density, moist_air_volume};
///
/// let density = moist_air_density(77.0, 0.01, 14.696)?;
/// assert!((density * moist_air_volume(77.0, 0.01, 14.696)? - 1.01).abs() < 1e-9);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// It builds on [`moist_air_volume`]. For dry air use [`dry_air_density`].
///
/// # See also
///
/// * [`moist_air_volume`]: volume per mass of dry air.
/// * [`dry_air_density`]: air with no water vapour.
/// * [`crate::batch::moist_air_density`]: the batch form.
/// * [`crate::ip32::moist_air_density`]: the `f32` form.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetMoistAirDensity` and its docstring
///   (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#moist_air_density`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetMoistAirDensity and its docstring;
///   read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn moist_air_density(t_dry_bulb: f64, hum_ratio: f64, pressure: f64) -> Result<f64, Error> {
    SYSTEM.moist_air_density(t_dry_bulb, hum_ratio, pressure)
}

/// Enthalpy of moist air per mass of dry air.
///
/// Tells you the heat content of moist air, for each kg of dry air in it. Use it to size heating,
/// cooling and drying.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degF. The source states no range. Tested from -148 to
///   392.
/// * `hum_ratio`: Humidity ratio, mass of water per mass of dry air, in lb/lb. Valid from 0
///   upward.
///
/// # Returns
///
/// Enthalpy of moist air per mass of dry air, in Btu/lb.
///
/// # Usage
///
/// Use for the enthalpy of humid air; for saturated air use [`sat_air_enthalpy`].
/// Inputs: `t_dry_bulb` in degF (tested -148 to 392), `hum_ratio` in lb/lb (0 or more).
/// The result is in Btu per lb of dry air, not of moist air.
/// Common mistakes: humidity ratio in grains per lb, or comparing with SI enthalpy.
/// Use [`crate::ip32`] only for `f32` data: it rounds the f64 result once, so it is less precise.
///
/// # Errors
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if `hum_ratio` is negative, or the result overflows.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::{moist_air_enthalpy, t_dry_bulb_from_enthalpy_and_hum_ratio};
///
/// let enthalpy = moist_air_enthalpy(77.0, 0.01)?;
/// let t_dry_bulb = t_dry_bulb_from_enthalpy_and_hum_ratio(enthalpy, 0.01)?;
/// assert!((t_dry_bulb - 77.0).abs() < 1e-9);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// It builds on [`dry_air_enthalpy`]. Solve it for temperature with
/// [`t_dry_bulb_from_enthalpy_and_hum_ratio`], or for the humidity ratio with
/// [`hum_ratio_from_enthalpy_and_t_dry_bulb`]. For full air use [`sat_air_enthalpy`]. For the
/// idea behind the method, read about the [Enthalpy](https://en.wikipedia.org/wiki/Enthalpy)
/// (Wikipedia).
///
/// # See also
///
/// * [`t_dry_bulb_from_enthalpy_and_hum_ratio`]: the inverse for temperature.
/// * [`hum_ratio_from_enthalpy_and_t_dry_bulb`]: the inverse for humidity ratio.
/// * [`sat_air_enthalpy`]: saturated air.
/// * [`crate::batch::moist_air_enthalpy`]: the batch form.
/// * [`crate::ip32::moist_air_enthalpy`]: the `f32` form.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetMoistAirEnthalpy` and its docstring
///   (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#moist_air_enthalpy`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetMoistAirEnthalpy and its docstring;
///   read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn moist_air_enthalpy(t_dry_bulb: f64, hum_ratio: f64) -> Result<f64, Error> {
    SYSTEM.moist_air_enthalpy(t_dry_bulb, hum_ratio)
}

/// Specific volume of moist air per mass of dry air.
///
/// Tells you how much space moist air takes, for each kg of dry air in it. Use it to size fans
/// and ducts.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// # Usage
///
/// Use for ft3 per lb of dry air; use [`moist_air_density`] for lb of moist air per ft3.
/// Pass `t_dry_bulb` in degF (above -459.67), `hum_ratio` in lb water/lb dry air
/// (nonnegative), and total `pressure` in psi (positive). No source temperature range
/// is stated; tested temperatures are -148 to 392 degF and pressures 0.145 to 145 psi.
/// Do not pass specific humidity as the humidity ratio; values below 1e-7 are floored.
/// Use f64 here for tighter precision; [`crate::ip32::moist_air_volume`] rounds to f32.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degF. The source states no range. Tested from -148 to
///   392.
/// * `hum_ratio`: Humidity ratio, mass of water per mass of dry air, in lb/lb. Valid from 0
///   upward.
/// * `pressure`: Total (atmospheric) pressure, in psi. The source states no range. Tested from
///   0.145 to 145. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Specific volume of moist air per mass of dry air, in ft3/lb.
///
/// # Errors
///
/// * [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite) if any input is NaN or infinite.
/// * [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange) if `hum_ratio` is negative,
///   `pressure` is nonpositive, `t_dry_bulb` is at or below -459.67 degF, or the
///   volume calculation is non-finite (reported against `pressure`).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::moist_air_volume;
///
/// let result = moist_air_volume(77.0, 0.004, 14.696)?;
/// let expected = 13.616462645362837_f64;
/// assert!((result - expected).abs() <= 1.0e-11_f64.max(1.0e-12 * expected.abs()));
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// It extends [`dry_air_volume`]. The mass of the moist air is (1 + W), so [`moist_air_density`]
/// divides by this volume. Reverse it for the temperature with
/// [`t_dry_bulb_from_moist_air_volume_and_hum_ratio`]. For the idea behind the method, read about
/// the [ideal gas law](https://en.wikipedia.org/wiki/Ideal_gas_law) (Wikipedia).
///
/// # See also
///
/// * [`t_dry_bulb_from_moist_air_volume_and_hum_ratio`]: inverse temperature calculation.
/// * [`dry_air_volume`]: volume without water vapour.
/// * [`moist_air_density`]: mass of moist air per volume.
/// * [`crate::ip32::moist_air_volume`]: f32 inputs and output.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetMoistAirVolume` and its docstring
///   (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#moist_air_volume`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetMoistAirVolume and its docstring;
///   read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn moist_air_volume(t_dry_bulb: f64, hum_ratio: f64, pressure: f64) -> Result<f64, Error> {
    SYSTEM.moist_air_volume(t_dry_bulb, hum_ratio, pressure)
}

/// Relative humidity from dry-bulb temperature, humidity ratio and pressure.
///
/// Tells you the relative humidity when you know how much water the air holds by mass. Use it to
/// show a humidity that people know.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// # Usage
///
/// Use when humidity ratio and total pressure are known; use [`rel_hum_from_vap_pres`]
/// when water-vapour partial pressure is known instead. Pass `t_dry_bulb` in degF
/// (-148 to 392), nonnegative `hum_ratio` in lb water/lb dry air, and positive
/// `pressure` in psi (tested 0.145 to 145; no source range stated).
/// The result is a fraction, not percent, and may exceed 1; ratios below 1e-7 are floored.
/// Use f64 here for tighter precision; [`crate::ip32::rel_hum_from_hum_ratio`] rounds to f32.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degF. Valid from -148 to 392.
/// * `hum_ratio`: Humidity ratio, mass of water per mass of dry air, in lb/lb. Valid from 0
///   upward.
/// * `pressure`: Total (atmospheric) pressure, in psi. The source states no range. Tested from
///   0.145 to 145. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Relative humidity, fraction, in 1.
///
/// # Errors
///
/// * [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite) if any input is NaN or infinite.
/// * [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange) if `t_dry_bulb` is outside
///   -148 to 392 degF, `hum_ratio` is negative, `pressure` is nonpositive, or the
///   calculated relative humidity overflows (reported against `pressure`).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::rel_hum_from_hum_ratio;
///
/// let result = rel_hum_from_hum_ratio(77.0, 0.004, 14.696)?;
/// let expected = 0.20431028102572255_f64;
/// assert!((result - expected).abs() <= 1.0e-12_f64.max(1.0e-11 * expected.abs()));
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// It is the reverse of [`hum_ratio_from_rel_hum`]. It uses [`vap_pres_from_hum_ratio`] and
/// [`sat_vap_pres`]. The function [`vapor_pressure_deficit`] builds on it.
///
/// # See also
///
/// * [`hum_ratio_from_rel_hum`]: inverse humidity-ratio calculation.
/// * [`rel_hum_from_vap_pres`]: use vapour pressure instead.
/// * [`crate::ip32::rel_hum_from_hum_ratio`]: f32 inputs and output.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetRelHumFromHumRatio` and its docstring
///   (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#rel_hum_from_hum_ratio`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetRelHumFromHumRatio and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn rel_hum_from_hum_ratio(
    t_dry_bulb: f64,
    hum_ratio: f64,
    pressure: f64,
) -> Result<f64, Error> {
    SYSTEM.rel_hum_from_hum_ratio(t_dry_bulb, hum_ratio, pressure)
}

/// Relative humidity from dry-bulb and dew-point temperatures.
///
/// Tells you the relative humidity when you know the air temperature and the dew point. Use it to
/// turn a dew-point reading into a humidity that people know.
///
/// # Usage
///
/// Use for relative humidity from a measured dew point; use [`rel_hum_from_t_wet_bulb`]
/// when a wet-bulb reading is available instead. Both `t_dry_bulb` and `t_dew_point`
/// are in degF, from -148 to 392 inclusive, with dew point at or below dry bulb.
/// The result is a fraction, not percent; do not supply temperatures in degC.
/// Use f64 here for tighter precision; [`crate::ip32::rel_hum_from_t_dew_point`] rounds to f32.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degF. Valid from -148 to 392.
/// * `t_dew_point`: Dew-point temperature, in degF. Valid from -148 to 392.
///
/// # Returns
///
/// Relative humidity, fraction, in 1.
///
/// # Errors
///
/// * [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite) if any input is NaN or infinite.
/// * [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange) if either temperature is
///   outside -148 to 392 degF.
/// * [`ErrorKind::InconsistentInputs`](crate::ErrorKind::InconsistentInputs) if
///   `t_dew_point` exceeds `t_dry_bulb`.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::rel_hum_from_t_dew_point;
///
/// let result = rel_hum_from_t_dew_point(77.0, 50.0)?;
/// let expected = 0.3874759943292407_f64;
/// assert!((result - expected).abs() <= 1.0e-12_f64.max(1.0e-12 * expected.abs()));
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// The reverse is [`t_dew_point_from_rel_hum`]. It uses [`sat_vap_pres`] twice. For a state from
/// a wet bulb, use [`rel_hum_from_t_wet_bulb`]. For the idea behind the method, read about the
/// [dew point](https://en.wikipedia.org/wiki/Dew_point) (Wikipedia).
///
/// # See also
///
/// * [`t_dew_point_from_rel_hum`]: inverse dew-point calculation.
/// * [`rel_hum_from_t_wet_bulb`]: use wet bulb and pressure instead.
/// * [`crate::ip32::rel_hum_from_t_dew_point`]: f32 inputs and output.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetRelHumFromTDewPoint` and its docstring
///   (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#rel_hum_from_t_dew_point`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetRelHumFromTDewPoint and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn rel_hum_from_t_dew_point(t_dry_bulb: f64, t_dew_point: f64) -> Result<f64, Error> {
    SYSTEM.rel_hum_from_t_dew_point(t_dry_bulb, t_dew_point)
}

/// Relative humidity from dry-bulb and wet-bulb temperatures and pressure.
///
/// Tells you the relative humidity when you know the dry-bulb and wet-bulb temperatures and the
/// pressure. Use it with a wet-bulb thermometer.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// # Usage
///
/// Use for relative humidity from a psychrometer; use [`rel_hum_from_t_dew_point`]
/// when dew point is known instead. Pass `t_dry_bulb` and `t_wet_bulb` in degF
/// (-148 to 392), with wet bulb at or below dry bulb, and positive total `pressure`
/// in psi (tested 0.145 to 145; no source range stated). Saturation pressure at
/// wet bulb must be below total pressure. The result is a fraction, not percent.
/// Use f64 here for tighter precision; [`crate::ip32::rel_hum_from_t_wet_bulb`] rounds to f32.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degF. Valid from -148 to 392.
/// * `t_wet_bulb`: Wet-bulb temperature, in degF. Valid from -148 to 392.
/// * `pressure`: Total (atmospheric) pressure, in psi. The source states no range. Tested from
///   0.145 to 145. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Relative humidity, fraction, in 1.
///
/// # Errors
///
/// * [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite) if any input is NaN or infinite.
/// * [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange) if either temperature is
///   outside -148 to 392 degF, `pressure` is nonpositive, the wet-bulb equation has
///   a nonpositive denominator, or an intermediate or final calculation is non-finite.
/// * [`ErrorKind::InconsistentInputs`](crate::ErrorKind::InconsistentInputs) if
///   `t_wet_bulb` exceeds `t_dry_bulb`, or saturation pressure at wet bulb is
///   at least `pressure`.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::rel_hum_from_t_wet_bulb;
///
/// let result = rel_hum_from_t_wet_bulb(77.0, 39.0, 14.696)?;
/// let expected = 5.140606415929875e-06_f64;
/// assert!((result - expected).abs() <= 1.0e-12_f64.max(1.0e-11 * expected.abs()));
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// It chains [`hum_ratio_from_t_wet_bulb`] and [`rel_hum_from_hum_ratio`]. The reverse is
/// [`t_wet_bulb_from_rel_hum`]. For the idea behind the method, read about the
/// [wet-bulb](https://en.wikipedia.org/wiki/Wet-bulb_temperature) (Wikipedia).
///
/// # See also
///
/// * [`t_wet_bulb_from_rel_hum`]: inverse wet-bulb calculation.
/// * [`rel_hum_from_t_dew_point`]: use dew point instead.
/// * [`crate::ip32::rel_hum_from_t_wet_bulb`]: f32 inputs and output.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetRelHumFromTWetBulb` and its docstring
///   (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#rel_hum_from_t_wet_bulb`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetRelHumFromTWetBulb and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn rel_hum_from_t_wet_bulb(
    t_dry_bulb: f64,
    t_wet_bulb: f64,
    pressure: f64,
) -> Result<f64, Error> {
    SYSTEM.rel_hum_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure)
}

/// Relative humidity from dry-bulb temperature and vapour pressure.
///
/// Tells you how full of water the air is, as a fraction, when you know the vapour pressure. Use
/// it to show a humidity that people know.
///
/// # Usage
///
/// Use when water-vapour partial pressure is known; use [`rel_hum_from_hum_ratio`]
/// when humidity ratio and total pressure are known instead. Pass `t_dry_bulb`
/// in degF (-148 to 392) and nonnegative `vap_pres` in psi.
/// Do not substitute total pressure for vapour pressure. The result is a fraction,
/// not percent, and supersaturated inputs can return values above 1.
/// Use f64 here for tighter precision; [`crate::ip32::rel_hum_from_vap_pres`] rounds to f32.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degF. Valid from -148 to 392.
/// * `vap_pres`: Partial pressure of water vapour in moist air, in psi. Valid from 0 upward.
///
/// # Returns
///
/// Relative humidity, fraction, in 1.
///
/// # Errors
///
/// * [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite) if any input is NaN or infinite.
/// * [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange) if `t_dry_bulb` is outside
///   -148 to 392 degF, `vap_pres` is negative, or the calculated relative humidity
///   overflows (reported against `vap_pres`).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::rel_hum_from_vap_pres;
///
/// let result = rel_hum_from_vap_pres(77.0, 0.2)?;
/// let expected = 0.43510818881548013_f64;
/// assert!((result - expected).abs() <= 1.0e-12_f64.max(1.0e-12 * expected.abs()));
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// It is the reverse of [`vap_pres_from_rel_hum`] and divides by [`sat_vap_pres`]. If you know
/// the humidity ratio instead of the vapour pressure, use [`rel_hum_from_hum_ratio`]. For the
/// idea behind the method, read about the [relative
/// humidity](https://en.wikipedia.org/wiki/Relative_humidity) (Wikipedia).
///
/// # See also
///
/// * [`vap_pres_from_rel_hum`]: inverse vapour-pressure calculation.
/// * [`rel_hum_from_hum_ratio`]: use humidity ratio and pressure instead.
/// * [`crate::ip32::rel_hum_from_vap_pres`]: f32 inputs and output.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetRelHumFromVapPres` and its docstring
///   (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#rel_hum_from_vap_pres`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetRelHumFromVapPres and its docstring;
///   read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn rel_hum_from_vap_pres(t_dry_bulb: f64, vap_pres: f64) -> Result<f64, Error> {
    SYSTEM.rel_hum_from_vap_pres(t_dry_bulb, vap_pres)
}

/// Enthalpy of saturated air from dry-bulb temperature and pressure.
///
/// Tells you the heat content of air that is full of water, at a given temperature and pressure.
/// Use it for cooling-coil and drying work.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// # Usage
///
/// Use for saturated-air enthalpy in Btu/lb dry air; use [`moist_air_enthalpy`]
/// for air with a known humidity ratio. Pass `t_dry_bulb` in degF (-148 to 392)
/// and positive total `pressure` in psi (tested 0.145 to 145; no source range stated).
/// Total pressure must exceed [`sat_vap_pres`] at this temperature.
/// Do not mix this IP enthalpy reference with SI enthalpy by a unit factor alone.
/// Use f64 here for tighter precision; [`crate::ip32::sat_air_enthalpy`] rounds to f32.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degF. Valid from -148 to 392.
/// * `pressure`: Total (atmospheric) pressure, in psi. The source states no range. Tested from
///   0.145 to 145. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Enthalpy of saturated air per mass of dry air, in Btu/lb.
///
/// # Errors
///
/// * [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite) if any input is NaN or infinite.
/// * [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange) if `t_dry_bulb` is outside
///   -148 to 392 degF, `pressure` is nonpositive, or the humidity-ratio or enthalpy
///   calculation is non-finite.
/// * [`ErrorKind::InconsistentInputs`](crate::ErrorKind::InconsistentInputs) if
///   saturation pressure at `t_dry_bulb` is at least `pressure`.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::sat_air_enthalpy;
///
/// let result = sat_air_enthalpy(77.0, 14.696)?;
/// let expected = 40.472515984608826_f64;
/// assert!((result - expected).abs() <= 1.0e-09_f64.max(1.0e-11 * expected.abs()));
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// It chains [`sat_hum_ratio`] and [`moist_air_enthalpy`]. Compare it with the enthalpy of your
/// air, to see how far the air is from full. For the idea behind the method, read about the
/// [enthalpy](https://en.wikipedia.org/wiki/Enthalpy) (Wikipedia).
///
/// # See also
///
/// * [`moist_air_enthalpy`]: enthalpy at a supplied humidity ratio.
/// * [`sat_hum_ratio`]: saturated humidity ratio instead.
/// * [`crate::ip32::sat_air_enthalpy`]: f32 inputs and output.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetSatAirEnthalpy` and its docstring
///   (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#sat_air_enthalpy`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetSatAirEnthalpy and its docstring;
///   read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn sat_air_enthalpy(t_dry_bulb: f64, pressure: f64) -> Result<f64, Error> {
    SYSTEM.sat_air_enthalpy(t_dry_bulb, pressure)
}

/// Humidity ratio of saturated air from dry-bulb temperature and pressure.
///
/// Tells you the most water that air can carry, in kg per kg of dry air, at a given temperature
/// and pressure. Use it to know when air is full.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// # Usage
///
/// Use for the saturation limit in lb water/lb dry air; use [`hum_ratio_from_rel_hum`]
/// for a specified relative humidity. Pass `t_dry_bulb` in degF (-148 to 392)
/// and positive total `pressure` in psi (tested 0.145 to 145; no source range stated).
/// Total pressure must exceed [`sat_vap_pres`] at this temperature.
/// This is a humidity ratio, not specific humidity; results are floored at 1e-7.
/// Use f64 here for tighter precision; [`crate::ip32::sat_hum_ratio`] rounds to f32.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degF. Valid from -148 to 392.
/// * `pressure`: Total (atmospheric) pressure, in psi. The source states no range. Tested from
///   0.145 to 145. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Humidity ratio of saturated air, in lb/lb.
///
/// # Errors
///
/// * [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite) if any input is NaN or infinite.
/// * [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange) if `t_dry_bulb` is outside
///   -148 to 392 degF, `pressure` is nonpositive, or the humidity-ratio calculation
///   overflows (reported against `pressure`).
/// * [`ErrorKind::InconsistentInputs`](crate::ErrorKind::InconsistentInputs) if
///   saturation pressure at `t_dry_bulb` is at least `pressure`.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::sat_hum_ratio;
///
/// let result = sat_hum_ratio(77.0, 14.696)?;
/// let expected = 0.020081041779684238_f64;
/// assert!((result - expected).abs() <= 1.0e-12_f64.max(1.0e-12 * expected.abs()));
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// It chains [`sat_vap_pres`] and [`hum_ratio_from_vap_pres`]. [`degree_of_saturation`] divides a
/// humidity ratio by it. [`sat_air_enthalpy`] uses it.
///
/// # See also
///
/// * [`hum_ratio_from_rel_hum`]: humidity ratio below saturation.
/// * [`sat_vap_pres`]: saturated vapour pressure instead.
/// * [`degree_of_saturation`]: compare actual and saturated humidity ratios.
/// * [`crate::ip32::sat_hum_ratio`]: f32 inputs and output.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetSatHumRatio` and its docstring (read:
///   direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#sat_hum_ratio`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetSatHumRatio and its docstring; read
///   directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn sat_hum_ratio(t_dry_bulb: f64, pressure: f64) -> Result<f64, Error> {
    SYSTEM.sat_hum_ratio(t_dry_bulb, pressure)
}

/// Saturation vapour pressure of water over ice or liquid water, from dry-bulb temperature.
///
/// Tells you the most water vapour that air can hold at a given temperature, written as a
/// pressure. Use it as the base of most humidity work.
///
/// The saturation pressure switches from the ice equation to the liquid-water equation at the
/// triple point; the two do not meet exactly (a step of about 6e-9 relative in SI).
///
/// # Usage
///
/// Use for saturation pressure in psi; use [`vap_pres_from_rel_hum`] for actual
/// vapour pressure at a specified relative humidity. Pass `t_dry_bulb` in degF,
/// from -148 to 392 inclusive. Do not pass degC or interpret the result as Pa.
/// The equation switches at the triple point, 32.018 degF, rather than at freezing.
/// Use f64 here for tighter precision; [`crate::ip32::sat_vap_pres`] rounds to f32.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degF. Valid from -148 to 392.
///
/// # Returns
///
/// Saturation vapour pressure, in psi.
///
/// # Errors
///
/// * [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite) if any input is NaN or infinite.
/// * [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange) if `t_dry_bulb` is outside
///   -148 to 392 degF.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::sat_vap_pres;
///
/// let result = sat_vap_pres(77.0)?;
/// let expected = 0.4596557939864829_f64;
/// assert!((result - expected).abs() <= 1.0e-10_f64.max(1.0e-12 * expected.abs()));
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// It is the base of the humidity functions. [`vap_pres_from_rel_hum`] multiplies it by the
/// relative humidity. [`rel_hum_from_vap_pres`] divides by it. [`sat_hum_ratio`] turns it into a
/// humidity ratio. For the idea behind the method, read about the [partial
/// pressure](https://en.wikipedia.org/wiki/Partial_pressure) (Wikipedia).
///
/// # See also
///
/// * [`vap_pres_from_rel_hum`]: actual vapour pressure.
/// * [`sat_hum_ratio`]: saturated humidity ratio at a total pressure.
/// * [`crate::ip32::sat_vap_pres`]: f32 inputs and output.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetSatVapPres` and its docstring (read:
///   direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#sat_vap_pres`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetSatVapPres and its docstring; read
///   directly.
/// * Meyer, D. and Thevenard, D. (2019), PsychroLib: a library of psychrometric functions to
///   calculate thermodynamic properties of air; Summary (paper/paper.md of the PsychroLib
///   repository at the same commit); read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn sat_vap_pres(t_dry_bulb: f64) -> Result<f64, Error> {
    SYSTEM.sat_vap_pres(t_dry_bulb)
}

/// Sea-level pressure from station pressure, altitude and dry-bulb temperature.
///
/// Tells you what the pressure would be at sea level, when you know the pressure at your height.
/// Use it to compare readings from places at different heights.
///
/// # Usage
///
/// Use to reduce an observed station pressure to sea level; use [`station_pressure`]
/// for the inverse, or [`standard_atm_pressure`] for a standard-atmosphere estimate.
/// Pass `station_pressure` in psi, `altitude` in ft and `t_dry_bulb` in degF.
/// No source ranges are stated; tested: 4.4 to 16 psi, -1000 to 30000 ft, -148 to 392 degF.
/// The mean air-column temperature must exceed absolute zero.
/// Supply station pressure, not a sea-level reading. Use f64 for tighter precision; [`crate::ip32::sea_level_pressure`] rounds to f32.
///
/// # Arguments
///
/// * `station_pressure`: Observed pressure at the station altitude, in psi. The source states no
///   range. Tested from 4.4 to 16.
/// * `altitude`: Altitude above sea level, in ft. The source states no range. Tested from -1000
///   to 30000.
/// * `t_dry_bulb`: Dry-bulb temperature, in degF. The source states no range. Tested from -148 to
///   392.
///
/// # Returns
///
/// Pressure reduced to sea level, in psi.
///
/// # Errors
///
/// * [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite) if any input is NaN or infinite.
/// * [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange) if the mean air-column
///   temperature (`t_dry_bulb + 0.0036 * altitude / 2`) is at or below -459.67 degF
///   (reported against `t_dry_bulb`), or the pressure calculation is non-finite
///   (reported against `altitude`).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::sea_level_pressure;
///
/// let result = sea_level_pressure(13.1, 1000.0, 77.0)?;
/// let expected = 13.56403196675614_f64;
/// assert!((result - expected).abs() <= 1.0e-10_f64.max(1.0e-12 * expected.abs()));
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// It is the reverse of [`station_pressure`]. Do not use its result for humidity work at the
/// station. For that, use the station pressure itself as the `pressure` input. For the idea
/// behind the method, read about the [hypsometric
/// equation](https://en.wikipedia.org/wiki/Hypsometric_equation) (Wikipedia).
///
/// # See also
///
/// * [`station_pressure`]: inverse altitude correction.
/// * [`standard_atm_pressure`]: standard-atmosphere estimate.
/// * [`crate::ip32::sea_level_pressure`]: f32 inputs and output.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetSeaLevelPressure` and its docstring
///   (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: Hess, Introduction to Theoretical Meteorology (1959). Further reading only.
/// See also: Stull, Meteorology for Scientists and Engineers, 2nd edition (2000). Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#sea_level_pressure`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetSeaLevelPressure and its docstring;
///   read directly.
/// * Hess (1959), Introduction to Theoretical Meteorology; missing; not read.
/// * Stull (2000), Meteorology for Scientists and Engineers; missing; not read.
pub fn sea_level_pressure(
    station_pressure: f64,
    altitude: f64,
    t_dry_bulb: f64,
) -> Result<f64, Error> {
    SYSTEM.sea_level_pressure(station_pressure, altitude, t_dry_bulb)
}

/// Specific humidity (water per mass of moist air) from humidity ratio.
///
/// Changes a humidity ratio into a specific humidity. The first counts water per kg of dry air.
/// The second counts water per kg of moist air.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// # Usage
///
/// Use to convert lb water/lb dry air to lb water/lb moist air; use
/// [`hum_ratio_from_specific_hum`] for the inverse. Pass nonnegative `hum_ratio`
/// in lb/lb. Do not confuse the two mass bases or pass a percentage.
/// Inputs below 1e-7, including zero, are floored, so zero does not return zero.
/// Use f64 here for tighter precision; [`crate::ip32::specific_hum_from_hum_ratio`] rounds to f32.
///
/// # Arguments
///
/// * `hum_ratio`: Humidity ratio, mass of water per mass of dry air, in lb/lb. Valid from 0
///   upward.
///
/// # Returns
///
/// Specific humidity, mass of water per mass of moist air, in lb/lb.
///
/// # Errors
///
/// * [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite) if any input is NaN or infinite.
/// * [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange) if `hum_ratio` is negative.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::specific_hum_from_hum_ratio;
///
/// let result = specific_hum_from_hum_ratio(0.01)?;
/// let expected = 0.009900990099009901_f64;
/// assert!((result - expected).abs() <= 1.0e-12_f64.max(1.0e-12 * expected.abs()));
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// It is the reverse of [`hum_ratio_from_specific_hum`]. Most other functions of this library
/// take the humidity ratio, so convert a specific humidity first. For the idea behind the method,
/// read about the [specific humidity](https://en.wikipedia.org/wiki/Specific_humidity)
/// (Wikipedia).
///
/// # See also
///
/// * [`hum_ratio_from_specific_hum`]: inverse mass-basis conversion.
/// * [`hum_ratio_from_rel_hum`]: obtain humidity ratio from relative humidity.
/// * [`crate::ip32::specific_hum_from_hum_ratio`]: f32 inputs and output.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetSpecificHumFromHumRatio` and its
///   docstring (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#specific_hum_from_hum_ratio`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetSpecificHumFromHumRatio and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn specific_hum_from_hum_ratio(hum_ratio: f64) -> Result<f64, Error> {
    crate::system::System::specific_hum_from_hum_ratio(hum_ratio)
}

/// Pressure of the standard atmosphere at an altitude.
///
/// Tells you the air pressure of a standard atmosphere at a height above sea level. Use it when
/// you have no barometer reading.
///
/// # Usage
///
/// Use for a standard-atmosphere pressure estimate in psi; use [`station_pressure`]
/// when sea-level pressure and local temperature are known. Pass `altitude` in ft,
/// not metres. No source range is stated; tested altitudes are -1000 to 30000 ft.
/// The formula requires `1 - 6.8754e-6 * altitude >= 0`; a zero base returns zero.
/// This estimate does not account for local weather.
/// Use f64 here for tighter precision; [`crate::ip32::standard_atm_pressure`] rounds to f32.
///
/// # Arguments
///
/// * `altitude`: Altitude above sea level, in ft. The source states no range. Tested from -1000
///   to 30000.
///
/// # Returns
///
/// Pressure of the standard atmosphere at the altitude, in psi.
///
/// # Errors
///
/// * [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite) if any input is NaN or infinite.
/// * [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange) if
///   `1 - 6.8754e-6 * altitude` is negative, or the pressure calculation is
///   non-finite (reported against `altitude`).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::standard_atm_pressure;
///
/// let result = standard_atm_pressure(1000.0)?;
/// let expected = 14.172651183508814_f64;
/// assert!((result - expected).abs() <= 1.0e-10_f64.max(1.0e-12 * expected.abs()));
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// Use [`station_pressure`] instead if you know the sea-level pressure of the day. The result is
/// the `pressure` input of most other functions. The matching temperature is
/// [`standard_atm_temperature`]. For the idea behind the method, read about the [standard
/// atmosphere](https://en.wikipedia.org/wiki/International_Standard_Atmosphere) (Wikipedia).
///
/// # See also
///
/// * [`standard_atm_temperature`]: temperature in the same model.
/// * [`station_pressure`]: use sea-level pressure and local temperature.
/// * [`crate::ip32::standard_atm_pressure`]: f32 inputs and output.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetStandardAtmPressure` and its docstring
///   (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#standard_atm_pressure`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetStandardAtmPressure and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn standard_atm_pressure(altitude: f64) -> Result<f64, Error> {
    SYSTEM.standard_atm_pressure(altitude)
}

/// Temperature of the standard atmosphere at an altitude.
///
/// Tells you the air temperature of a standard atmosphere at a height above sea level. Use it as
/// a default when you have no measured temperature.
///
/// # Usage
///
/// Use for a standard-atmosphere temperature estimate in degF; use
/// [`standard_atm_pressure`] for the corresponding pressure estimate.
/// Pass finite `altitude` in ft, not metres. No source range is stated;
/// tested altitudes are -1000 to 30000 ft. This is a model temperature,
/// not a substitute for a measured local dry-bulb temperature.
/// Use f64 here for tighter precision; [`crate::ip32::standard_atm_temperature`] rounds to f32.
///
/// # Arguments
///
/// * `altitude`: Altitude above sea level, in ft. The source states no range. Tested from -1000
///   to 30000.
///
/// # Returns
///
/// Temperature of the standard atmosphere at the altitude, in degF.
///
/// # Errors
///
/// * [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite) if any input is NaN or infinite.
///
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::standard_atm_temperature;
///
/// let result = standard_atm_temperature(1000.0)?;
/// let expected = 55.4338_f64;
/// assert!((result - expected).abs() <= 2.0e-09_f64.max(1.0e-12 * expected.abs()));
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// It pairs with [`standard_atm_pressure`]. Both describe the same model atmosphere. For the idea
/// behind the method, read about the [standard
/// atmosphere](https://en.wikipedia.org/wiki/International_Standard_Atmosphere) (Wikipedia).
///
/// # See also
///
/// * [`standard_atm_pressure`]: pressure in the same model.
/// * [`sea_level_pressure`]: reduce pressure using local temperature.
/// * [`crate::ip32::standard_atm_temperature`]: f32 inputs and output.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetStandardAtmTemperature` and its
///   docstring (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#standard_atm_temperature`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetStandardAtmTemperature and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn standard_atm_temperature(altitude: f64) -> Result<f64, Error> {
    SYSTEM.standard_atm_temperature(altitude)
}

/// Station pressure from sea-level pressure, altitude and dry-bulb temperature (inverse of `sea_level_pressure`).
///
/// Tells you the pressure that a barometer shows at your height, when you know the sea-level
/// pressure of a weather report. It is the reverse of `sea_level_pressure`.
///
/// # Usage
///
/// Use to recover pressure at an altitude from sea-level pressure; use
/// [`sea_level_pressure`] for the inverse, or [`standard_atm_pressure`] for a model estimate.
/// Pass `sea_level_pressure` in psi, `altitude` in ft and `t_dry_bulb` in degF.
/// No source ranges are stated; tested: 4.4 to 16 psi, -1000 to 30000 ft, -148 to 392 degF.
/// The mean air-column temperature must exceed absolute zero.
/// Use local pressure in humidity calculations. Use f64 for tighter precision; [`crate::ip32::station_pressure`] rounds to f32.
///
/// # Arguments
///
/// * `sea_level_pressure`: Pressure reduced to sea level, in psi. The source states no range.
///   Tested from 4.4 to 16.
/// * `altitude`: Altitude above sea level, in ft. The source states no range. Tested from -1000
///   to 30000.
/// * `t_dry_bulb`: Dry-bulb temperature, in degF. The source states no range. Tested from -148 to
///   392.
///
/// # Returns
///
/// Observed pressure at the station altitude, in psi.
///
/// # Errors
///
/// * [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite) if any input is NaN or infinite.
/// * [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange) if the mean air-column
///   temperature (`t_dry_bulb + 0.0036 * altitude / 2`) is at or below -459.67 degF
///   (reported against `t_dry_bulb`), or the pressure calculation is non-finite
///   (reported against `altitude`).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::station_pressure;
///
/// let result = station_pressure(14.696, 1000.0, 77.0)?;
/// let expected = 14.193242869954759_f64;
/// assert!((result - expected).abs() <= 1.0e-10_f64.max(1.0e-12 * expected.abs()));
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// It is the reverse of [`sea_level_pressure`]. Use its result as the `pressure` input of the
/// humidity functions at your site. With no reading, use [`standard_atm_pressure`]. For the idea
/// behind the method, read about the [hypsometric
/// equation](https://en.wikipedia.org/wiki/Hypsometric_equation) (Wikipedia).
///
/// # See also
///
/// * [`sea_level_pressure`]: inverse altitude correction.
/// * [`standard_atm_pressure`]: standard-atmosphere estimate.
/// * [`crate::ip32::station_pressure`]: f32 inputs and output.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetStationPressure` and its docstring
///   (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: Hess, Introduction to Theoretical Meteorology (1959). Further reading only.
/// See also: Stull, Meteorology for Scientists and Engineers, 2nd edition (2000). Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#station_pressure`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetStationPressure and its docstring;
///   read directly.
/// * Hess (1959), Introduction to Theoretical Meteorology; missing; not read.
/// * Stull (2000), Meteorology for Scientists and Engineers; missing; not read.
pub fn station_pressure(
    sea_level_pressure: f64,
    altitude: f64,
    t_dry_bulb: f64,
) -> Result<f64, Error> {
    SYSTEM.station_pressure(sea_level_pressure, altitude, t_dry_bulb)
}

/// Dew-point temperature from dry-bulb temperature, humidity ratio and pressure.
///
/// Tells you the dew point when you know how much water the air holds by mass. Use it when your
/// data is a humidity ratio.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// Calculated dew-point and wet-bulb temperatures meet a solver tolerance of 1e-9 K
/// (1.8e-9 degF). The calculation always terminates.
///
/// # Usage
///
/// Use for dew point in degF when humidity ratio and total pressure are known;
/// use [`t_dew_point_from_rel_hum`] when relative humidity is known instead.
/// Pass `t_dry_bulb` in degF (-148 to 392), nonnegative `hum_ratio` in lb water/lb dry air,
/// and positive `pressure` in psi (tested 0.145 to 145; no source range stated).
/// Ratios below 1e-7 are floored; very dry states can still be outside the solver range.
/// The result is capped at dry bulb. Use f64 for tighter precision; [`crate::ip32::t_dew_point_from_hum_ratio`] rounds to f32.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degF. Valid from -148 to 392.
/// * `hum_ratio`: Humidity ratio, mass of water per mass of dry air, in lb/lb. Valid from 0
///   upward.
/// * `pressure`: Total (atmospheric) pressure, in psi. The source states no range. Tested from
///   0.145 to 145. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Dew-point temperature, in degF.
///
/// # Errors
///
/// * [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite) if any input is NaN or infinite.
/// * [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange) if `t_dry_bulb` is outside
///   -148 to 392 degF, `hum_ratio` is negative, `pressure` is nonpositive, or the
///   derived vapour pressure is outside the saturation-pressure range for
///   -148 to 392 degF (reported against `hum_ratio`).
/// * [`ErrorKind::NoConvergence`](crate::ErrorKind::NoConvergence) if the capped
///   dew-point solver ends without meeting its tolerance.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::t_dew_point_from_hum_ratio;
///
/// let result = t_dew_point_from_hum_ratio(77.0, 0.004, 14.696)?;
/// let expected = 33.4338430020023_f64;
/// assert!((result - expected).abs() <= 2.0e-09_f64.max(1.0e-11 * expected.abs()));
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// It chains [`vap_pres_from_hum_ratio`] and [`t_dew_point_from_vap_pres`]. The reverse is
/// [`hum_ratio_from_t_dew_point`]. For the idea behind the method, read about the [dew
/// point](https://en.wikipedia.org/wiki/Dew_point) (Wikipedia).
///
/// # See also
///
/// * [`hum_ratio_from_t_dew_point`]: humidity ratio from dew point and pressure.
/// * [`t_dew_point_from_rel_hum`]: use relative humidity instead.
/// * [`t_dew_point_from_vap_pres`]: use vapour pressure instead.
/// * [`crate::ip32::t_dew_point_from_hum_ratio`]: f32 inputs and output.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetTDewPointFromHumRatio` and its
///   docstring (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#t_dew_point_from_hum_ratio`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetTDewPointFromHumRatio and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn t_dew_point_from_hum_ratio(
    t_dry_bulb: f64,
    hum_ratio: f64,
    pressure: f64,
) -> Result<f64, Error> {
    SYSTEM.t_dew_point_from_hum_ratio(t_dry_bulb, hum_ratio, pressure)
}

/// Dew-point temperature from dry-bulb temperature and relative humidity.
///
/// Tells you the temperature at which the air starts to drop water, when you know the temperature
/// and the relative humidity. Use it to check if a wall or a pipe will get wet.
///
/// Calculated dew-point and wet-bulb temperatures meet a solver tolerance of 1e-9 K
/// (1.8e-9 degF). The calculation always terminates.
///
/// # Usage
///
/// Use for dew point in degF from a humidity sensor; use [`t_dew_point_from_hum_ratio`]
/// when humidity ratio and total pressure are known. Pass `t_dry_bulb` in degF
/// (-148 to 392) and `rel_hum` as a fraction from 0 to 1, not a percentage.
/// Zero humidity and sufficiently small positive humidity have no dew point in the
/// supported temperature range and return an error.
/// Use f64 here for tighter precision; [`crate::ip32::t_dew_point_from_rel_hum`] rounds to f32.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degF. Valid from -148 to 392.
/// * `rel_hum`: Relative humidity, fraction, in 1. Valid from 0 to 1.
///
/// # Returns
///
/// Dew-point temperature, in degF.
///
/// # Errors
///
/// * [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite) if any input is NaN or infinite.
/// * [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange) if `t_dry_bulb` is outside
///   -148 to 392 degF, `rel_hum` is outside 0 to 1, or the derived vapour pressure
///   is below saturation pressure at -148 degF (reported against `rel_hum`;
///   includes zero humidity and sufficiently small positive humidity).
/// * [`ErrorKind::NoConvergence`](crate::ErrorKind::NoConvergence) if the capped
///   dew-point solver ends without meeting its tolerance.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::t_dew_point_from_rel_hum;
///
/// let result = t_dew_point_from_rel_hum(77.0, 0.5)?;
/// let expected = 56.95515142347439_f64;
/// assert!((result - expected).abs() <= 2.0e-09_f64.max(1.0e-11 * expected.abs()));
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// It chains [`vap_pres_from_rel_hum`] and [`t_dew_point_from_vap_pres`]. The reverse is
/// [`rel_hum_from_t_dew_point`]. [`calc_from_rel_hum`] returns it with other values. For the idea
/// behind the method, read about the [dew point](https://en.wikipedia.org/wiki/Dew_point)
/// (Wikipedia).
///
/// # See also
///
/// * [`rel_hum_from_t_dew_point`]: inverse relative-humidity calculation.
/// * [`t_dew_point_from_hum_ratio`]: use humidity ratio and pressure instead.
/// * [`crate::ip32::t_dew_point_from_rel_hum`]: f32 inputs and output.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetTDewPointFromRelHum` and its docstring
///   (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#t_dew_point_from_rel_hum`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetTDewPointFromRelHum and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn t_dew_point_from_rel_hum(t_dry_bulb: f64, rel_hum: f64) -> Result<f64, Error> {
    SYSTEM.t_dew_point_from_rel_hum(t_dry_bulb, rel_hum)
}

/// Dew-point temperature from dry-bulb and wet-bulb temperatures and pressure.
///
/// Tells you the dew point when you know the dry-bulb and wet-bulb temperatures and the pressure.
/// Use it when you have a wet-bulb thermometer.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// Calculated dew-point and wet-bulb temperatures meet a solver tolerance of 1e-9 K
/// (1.8e-9 degF). The calculation always terminates.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degF. Valid from -148 to 392.
/// * `t_wet_bulb`: Wet-bulb temperature, in degF. Valid from -148 to 392.
/// * `pressure`: Total (atmospheric) pressure, in psi. The source states no range. Tested from
///   0.145 to 145. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Dew-point temperature, in degF.
///
/// # Usage
///
/// Use measured dry- and wet-bulb temperatures to find the dew point in degF;
/// use [`t_dew_point_from_rel_hum`] when relative humidity is known instead.
/// Both temperatures must be in -148..=392 degF, with wet bulb at most dry bulb.
/// Supply positive total pressure in psi, not Pa; no upper pressure limit is stated.
/// The intermediate humidity ratio is floored at 1e-7 lb/lb.
/// Use f64 here for precision; [`crate::ip32::t_dew_point_from_t_wet_bulb`] accepts f32
/// with the specification's 2-ULP rounding allowance.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if any input is NaN or infinite;
/// * `out_of_range` if either temperature is outside -148..=392 degF, pressure is
///   nonpositive, an intermediate calculation overflows, or the derived vapour
///   pressure lies outside the saturation-pressure range at those endpoints;
/// * `inconsistent_inputs` if wet bulb exceeds dry bulb, or saturation pressure
///   at the wet bulb is at least total pressure;
/// * `no_convergence` if the capped dew-point solver cannot meet its tolerance.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::t_dew_point_from_t_wet_bulb;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let dew_point = t_dew_point_from_t_wet_bulb(32.0, 32.0, 8.7)?;
///     // Saturated air has the same dry bulb, wet bulb, and dew point.
///     assert!((dew_point - 32.0).abs() <= 2e-9);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It chains [`hum_ratio_from_t_wet_bulb`] and [`t_dew_point_from_hum_ratio`]. The reverse is
/// [`t_wet_bulb_from_t_dew_point`]. For the idea behind the method, read about the
/// [wet-bulb](https://en.wikipedia.org/wiki/Wet-bulb_temperature) (Wikipedia).
///
/// # See also
///
/// * [`t_dew_point_from_rel_hum`]: dew point from relative humidity.
/// * [`t_wet_bulb_from_t_dew_point`]: reverse temperature relation.
/// * [`crate::ip32::t_dew_point_from_t_wet_bulb`]: f32 inputs and output.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetTDewPointFromTWetBulb` and its
///   docstring (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#t_dew_point_from_t_wet_bulb`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetTDewPointFromTWetBulb and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn t_dew_point_from_t_wet_bulb(
    t_dry_bulb: f64,
    t_wet_bulb: f64,
    pressure: f64,
) -> Result<f64, Error> {
    SYSTEM.t_dew_point_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure)
}

/// Dew-point temperature from vapour pressure, by inverting `PsychroLib` `GetSatVapPres`.
///
/// Tells you the dew point when you know the vapour pressure. Use it when your data is a pressure
/// of water vapour.
///
/// Calculated dew-point and wet-bulb temperatures meet a solver tolerance of 1e-9 K
/// (1.8e-9 degF). The calculation always terminates.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degF. Valid from -148 to 392.
/// * `vap_pres`: Partial pressure of water vapour in moist air, in psi. Valid from 2.03793e-07 to
///   225.544.
///
/// # Returns
///
/// Dew-point temperature, in degF.
///
/// # Usage
///
/// Use a known vapour partial pressure to find dew point in degF; use
/// [`t_dew_point_from_hum_ratio`] when moisture is given as a mass ratio.
/// Dry bulb must be in -148..=392 degF. Vapour pressure is in psi, between
/// `sat_vap_pres(-148.0)?` and `sat_vap_pres(392.0)?`, inclusive.
/// Use those computed bounds: the specification's decimal bounds are rounded.
/// Zero vapour pressure is invalid; the result is capped at dry bulb.
/// Use f64 here for precision; [`crate::ip32::t_dew_point_from_vap_pres`] accepts f32
/// with the specification's 2-ULP rounding allowance.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if either input is NaN or infinite;
/// * `out_of_range` if dry bulb is outside -148..=392 degF, or vapour pressure is
///   outside the inclusive saturation-pressure bounds described under Usage;
/// * `no_convergence` if the capped dew-point solver cannot meet its tolerance.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::t_dew_point_from_vap_pres;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let vap_pres = ricemath_psychro::ip::vap_pres_from_t_dew_point(32.0)?;
///     let dew_point = t_dew_point_from_vap_pres(32.0, vap_pres)?;
///     assert!((dew_point - 32.0).abs() <= 2e-9);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It is the reverse of [`vap_pres_from_t_dew_point`]. Other dew-point functions, such as
/// [`t_dew_point_from_rel_hum`] and [`t_dew_point_from_hum_ratio`], end with this search. For the
/// idea behind the method, read about the [dew point](https://en.wikipedia.org/wiki/Dew_point)
/// (Wikipedia).
///
/// # See also
///
/// * [`vap_pres_from_t_dew_point`]: reverse conversion.
/// * [`t_dew_point_from_rel_hum`]: dew point from relative humidity.
/// * [`crate::ip32::t_dew_point_from_vap_pres`]: f32 inputs and output.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetTDewPointFromVapPres` and its docstring
///   (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#t_dew_point_from_vap_pres`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetTDewPointFromVapPres and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn t_dew_point_from_vap_pres(t_dry_bulb: f64, vap_pres: f64) -> Result<f64, Error> {
    SYSTEM.t_dew_point_from_vap_pres(t_dry_bulb, vap_pres)
}

/// Dry-bulb temperature from moist-air enthalpy and humidity ratio.
///
/// Tells you the air temperature when you know the heat content and the humidity ratio. Use it to
/// undo a moist-air enthalpy calculation.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// # Arguments
///
/// * `enthalpy`: Enthalpy of moist air per mass of dry air, in Btu/lb. The source states no
///   range. Tested from -15 to 1010.
/// * `hum_ratio`: Humidity ratio, mass of water per mass of dry air, in lb/lb. Valid from 0
///   upward.
///
/// # Returns
///
/// Dry-bulb temperature, in degF.
///
/// # Usage
///
/// Recover dry-bulb temperature in degF from enthalpy in Btu/lb of dry air
/// and nonnegative humidity ratio in lb water/lb dry air. Use
/// [`t_dry_bulb_from_moist_air_volume_and_hum_ratio`] for a volume measurement.
/// No enthalpy range is stated; -15..=1010 Btu/lb is the tested interval.
/// Do not use SI enthalpy: its reference zero differs. Humidity ratios below
/// 1e-7 are raised to that floor, so zero does not mean exactly dry air.
/// Use f64 here for precision; [`crate::ip32::t_dry_bulb_from_enthalpy_and_hum_ratio`] accepts f32
/// with the specification's 2-ULP rounding allowance.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if either input is NaN or infinite;
/// * `out_of_range` if humidity ratio is negative, or the calculation produces
///   a non-finite result (reported against `enthalpy`).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::t_dry_bulb_from_enthalpy_and_hum_ratio;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let enthalpy = ricemath_psychro::ip::moist_air_enthalpy(32.0, 1e-5)?;
///     let dry_bulb = t_dry_bulb_from_enthalpy_and_hum_ratio(enthalpy, 1e-5)?;
///     assert!((dry_bulb - 32.0).abs() <= 2e-9);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It is the reverse of [`moist_air_enthalpy`] for the temperature. The sibling
/// [`hum_ratio_from_enthalpy_and_t_dry_bulb`] solves for the humidity ratio instead.
///
/// # See also
///
/// * [`moist_air_enthalpy`]: reverse relation.
/// * [`hum_ratio_from_enthalpy_and_t_dry_bulb`]: solve for humidity ratio.
/// * [`crate::ip32::t_dry_bulb_from_enthalpy_and_hum_ratio`]: f32 inputs and output.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetTDryBulbFromEnthalpyAndHumRatio` and
///   its docstring (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#t_dry_bulb_from_enthalpy_and_hum_ratio`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetTDryBulbFromEnthalpyAndHumRatio and
///   its docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn t_dry_bulb_from_enthalpy_and_hum_ratio(enthalpy: f64, hum_ratio: f64) -> Result<f64, Error> {
    SYSTEM.t_dry_bulb_from_enthalpy_and_hum_ratio(enthalpy, hum_ratio)
}

/// Dry-bulb temperature from moist-air specific volume, humidity ratio and pressure.
///
/// Tells you the air temperature when you know the volume of the air and the humidity ratio. Use
/// it to undo a moist-air volume calculation.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// # Arguments
///
/// * `volume`: Specific volume of moist air per mass of dry air, in ft3/lb. The source states no
///   range. Tested from 8 to 25.
/// * `hum_ratio`: Humidity ratio, mass of water per mass of dry air, in lb/lb. Valid from 0
///   upward.
/// * `pressure`: Total (atmospheric) pressure, in psi. The source states no range. Tested from
///   0.145 to 145. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Dry-bulb temperature, in degF.
///
/// # Usage
///
/// Recover dry-bulb temperature in degF from volume in ft3/lb of dry air,
/// nonnegative humidity ratio in lb/lb, and positive total pressure in psi.
/// Use [`t_dry_bulb_from_enthalpy_and_hum_ratio`] when enthalpy is known instead.
/// No volume range or upper pressure limit is stated; volume is tested over
/// 8..=25 ft3/lb. Do not use density as volume or Pa as pressure.
/// Humidity ratios below 1e-7 lb/lb are raised to that floor.
/// Use f64 here for precision; [`crate::ip32::t_dry_bulb_from_moist_air_volume_and_hum_ratio`] accepts f32
/// with the specification's 2-ULP rounding allowance.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if any input is NaN or infinite;
/// * `out_of_range` if humidity ratio is negative, pressure is nonpositive, or
///   the calculation produces a non-finite result (reported against `volume`).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::t_dry_bulb_from_moist_air_volume_and_hum_ratio;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let volume = ricemath_psychro::ip::moist_air_volume(32.0, 1e-5, 8.7)?;
///     let dry_bulb = t_dry_bulb_from_moist_air_volume_and_hum_ratio(volume, 1e-5, 8.7)?;
///     assert!((dry_bulb - 32.0).abs() <= 2e-9);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It is the reverse of [`moist_air_volume`] for the temperature.
///
/// # See also
///
/// * [`moist_air_volume`]: reverse relation.
/// * [`t_dry_bulb_from_enthalpy_and_hum_ratio`]: temperature from enthalpy.
/// * [`crate::ip32::t_dry_bulb_from_moist_air_volume_and_hum_ratio`]: f32 inputs and output.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetTDryBulbFromMoistAirVolumeAndHumRatio`
///   and its docstring (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#t_dry_bulb_from_moist_air_volume_and_hum_ratio`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function
///   GetTDryBulbFromMoistAirVolumeAndHumRatio and its docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn t_dry_bulb_from_moist_air_volume_and_hum_ratio(
    volume: f64,
    hum_ratio: f64,
    pressure: f64,
) -> Result<f64, Error> {
    SYSTEM.t_dry_bulb_from_moist_air_volume_and_hum_ratio(volume, hum_ratio, pressure)
}

/// Convert a temperature from degrees Rankine to degrees Fahrenheit.
///
/// Changes a temperature from degrees Rankine to degrees Fahrenheit. Use it to show an absolute
/// IP temperature in a common scale.
///
/// # Arguments
///
/// * `t_rankine`: Temperature in degrees Rankine, in degR. The source states no range. Tested
///   from 311.67 to 851.67.
///
/// # Returns
///
/// Temperature in degrees Fahrenheit, in degF.
///
/// # Usage
///
/// Convert an absolute temperature in degR to degF; use
/// [`t_rankine_from_t_fahrenheit`] for the reverse conversion.
/// No input range is enforced beyond finiteness; the specification tests
/// 311.67..=851.67 degR. This is a scale shift, not a physical-validity check:
/// negative Rankine values are accepted. Do not pass Kelvin as Rankine.
/// Use f64 here for precision; [`crate::ip32::t_fahrenheit_from_t_rankine`] accepts f32
/// with the specification's 2-ULP rounding allowance.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if `t_rankine` is NaN or infinite;
/// * `out_of_range` if the scale shift produces a non-finite result.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::t_fahrenheit_from_t_rankine;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let fahrenheit = t_fahrenheit_from_t_rankine(419.67)?;
///     assert!((fahrenheit - (-40.0)).abs() <= 2e-9);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It undoes [`t_rankine_from_t_fahrenheit`]. It is the IP counterpart of
/// `t_celsius_from_t_kelvin`. For the idea behind the method, read about the
/// [Fahrenheit](https://en.wikipedia.org/wiki/Fahrenheit) (Wikipedia).
///
/// # See also
///
/// * [`t_rankine_from_t_fahrenheit`]: reverse conversion.
/// * [`crate::si::t_celsius_from_t_kelvin`]: SI absolute-to-relative conversion.
/// * [`crate::ip32::t_fahrenheit_from_t_rankine`]: f32 inputs and output.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetTFahrenheitFromTRankine` and its
///   docstring (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#t_fahrenheit_from_t_rankine`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetTFahrenheitFromTRankine and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn t_fahrenheit_from_t_rankine(t_rankine: f64) -> Result<f64, Error> {
    crate::system::shift("t_rankine", t_rankine, -459.67)
}

/// Convert a temperature from degrees Fahrenheit to degrees Rankine.
///
/// Changes a temperature from degrees Fahrenheit to degrees Rankine. Use it for work in
/// inch-pound (IP) units.
///
/// # Arguments
///
/// * `t_fahrenheit`: Temperature in degrees Fahrenheit, in degF. The source states no range.
///   Tested from -148 to 392.
///
/// # Returns
///
/// Temperature in degrees Rankine, in degR.
///
/// # Usage
///
/// Convert a temperature in degF to absolute temperature in degR; use
/// [`t_fahrenheit_from_t_rankine`] for the reverse conversion.
/// No input range is enforced beyond finiteness; the specification tests
/// -148..=392 degF. Values below absolute zero are accepted by this scale shift.
/// The result is Rankine, not Kelvin.
/// Use f64 here for precision; [`crate::ip32::t_rankine_from_t_fahrenheit`] accepts f32
/// with the specification's 2-ULP rounding allowance.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if `t_fahrenheit` is NaN or infinite;
/// * `out_of_range` if the scale shift produces a non-finite result.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::t_rankine_from_t_fahrenheit;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let rankine = t_rankine_from_t_fahrenheit(-40.0)?;
///     assert!((rankine - 419.67).abs() <= 2e-9);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It is the IP counterpart of `t_kelvin_from_t_celsius`. Reverse it with
/// [`t_fahrenheit_from_t_rankine`]. For the idea behind the method, read about the [Rankine
/// scale](https://en.wikipedia.org/wiki/Rankine_scale) (Wikipedia).
///
/// # See also
///
/// * [`t_fahrenheit_from_t_rankine`]: reverse conversion.
/// * [`crate::si::t_kelvin_from_t_celsius`]: SI relative-to-absolute conversion.
/// * [`crate::ip32::t_rankine_from_t_fahrenheit`]: f32 inputs and output.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetTRankineFromTFahrenheit` and its
///   docstring (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#t_rankine_from_t_fahrenheit`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetTRankineFromTFahrenheit and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn t_rankine_from_t_fahrenheit(t_fahrenheit: f64) -> Result<f64, Error> {
    crate::system::shift("t_fahrenheit", t_fahrenheit, 459.67)
}

/// Wet-bulb temperature from dry-bulb temperature, humidity ratio and pressure, by solving `PsychroLib` `GetHumRatioFromTWetBulb`.
///
/// Tells you what a wet-bulb thermometer would show, when you know how much water the air holds
/// by mass. Use it when your data is a humidity ratio.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// Calculated dew-point and wet-bulb temperatures meet a solver tolerance of 1e-9 K
/// (1.8e-9 degF). The calculation always terminates.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degF. Valid from -148 to 392.
/// * `hum_ratio`: Humidity ratio, mass of water per mass of dry air, in lb/lb. Valid from 0
///   upward.
/// * `pressure`: Total (atmospheric) pressure, in psi. The source states no range. Tested from
///   0.145 to 145. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Wet-bulb temperature, in degF.
///
/// # Usage
///
/// Find wet-bulb temperature in degF from dry bulb in -148..=392 degF,
/// nonnegative humidity ratio in lb water/lb dry air, and positive pressure in psi.
/// Use [`t_wet_bulb_from_rel_hum`] for relative humidity instead of a mass ratio.
/// No upper pressure limit is stated. Ratios below 1e-7 are floored;
/// extremely dry or low-pressure states can lie outside the dew-point solver's
/// vapour-pressure range. Do not supply specific humidity as humidity ratio.
/// Use f64 here for precision; [`crate::ip32::t_wet_bulb_from_hum_ratio`] accepts f32
/// with the specification's 2-ULP rounding allowance.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if any input is NaN or infinite;
/// * `out_of_range` if dry bulb is outside -148..=392 degF, humidity ratio is
///   negative, pressure is nonpositive, or derived vapour pressure is outside
///   the saturation-pressure range at those endpoints; also for a nonpositive
///   wet-bulb equation denominator or a non-finite intermediate result;
/// * `no_convergence` if either capped solver cannot meet its tolerance.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::t_wet_bulb_from_hum_ratio;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let ratio = ricemath_psychro::ip::sat_hum_ratio(32.0, 8.7)?;
///     let wet_bulb = t_wet_bulb_from_hum_ratio(32.0, ratio, 8.7)?;
///     assert!((wet_bulb - 32.0).abs() <= 2e-9);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It is the reverse of [`hum_ratio_from_t_wet_bulb`]. The other wet-bulb functions,
/// [`t_wet_bulb_from_rel_hum`] and [`t_wet_bulb_from_t_dew_point`], call it. For the idea behind
/// the method, read about the [bisection method](https://en.wikipedia.org/wiki/Bisection_method)
/// (Wikipedia).
///
/// # See also
///
/// * [`hum_ratio_from_t_wet_bulb`]: reverse relation.
/// * [`t_wet_bulb_from_rel_hum`]: relative humidity input.
/// * [`crate::ip32::t_wet_bulb_from_hum_ratio`]: f32 inputs and output.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetTWetBulbFromHumRatio` and its docstring
///   (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#t_wet_bulb_from_hum_ratio`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetTWetBulbFromHumRatio and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn t_wet_bulb_from_hum_ratio(
    t_dry_bulb: f64,
    hum_ratio: f64,
    pressure: f64,
) -> Result<f64, Error> {
    SYSTEM.t_wet_bulb_from_hum_ratio(t_dry_bulb, hum_ratio, pressure)
}

/// Wet-bulb temperature from dry-bulb temperature, relative humidity and pressure.
///
/// Tells you what a wet-bulb thermometer would show, when you know the temperature, the relative
/// humidity and the pressure. Use it for cooling and heat-stress work.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// Calculated dew-point and wet-bulb temperatures meet a solver tolerance of 1e-9 K
/// (1.8e-9 degF). The calculation always terminates.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degF. Valid from -148 to 392.
/// * `rel_hum`: Relative humidity, fraction, in 1. Valid from 0 to 1.
/// * `pressure`: Total (atmospheric) pressure, in psi. The source states no range. Tested from
///   0.145 to 145. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Wet-bulb temperature, in degF.
///
/// # Usage
///
/// Find wet-bulb temperature in degF from dry bulb in -148..=392 degF,
/// relative humidity in 0..=1, and positive total pressure in psi.
/// Use [`t_wet_bulb_from_hum_ratio`] when a humidity ratio is known instead.
/// No upper pressure limit is stated. Supply humidity as a fraction, not percent.
/// The intermediate humidity ratio is floored at 1e-7 lb/lb; sufficiently dry
/// or low-pressure states can still fall outside the dew-point solver's range.
/// Use f64 here for precision; [`crate::ip32::t_wet_bulb_from_rel_hum`] accepts f32
/// with the specification's 2-ULP rounding allowance.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if any input is NaN or infinite;
/// * `out_of_range` if dry bulb is outside -148..=392 degF, relative humidity is
///   outside 0..=1, pressure is nonpositive, or derived vapour pressure is outside
///   the dew-point solver's range; also for a nonpositive wet-bulb equation
///   denominator or a non-finite intermediate result;
/// * `inconsistent_inputs` if actual vapour pressure is at least total pressure;
/// * `no_convergence` if either capped solver cannot meet its tolerance.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::t_wet_bulb_from_rel_hum;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let wet_bulb = t_wet_bulb_from_rel_hum(32.0, 1.0, 8.7)?;
///     // At saturation the wet bulb equals the dry bulb.
///     assert!((wet_bulb - 32.0).abs() <= 2e-9);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It chains [`hum_ratio_from_rel_hum`] and [`t_wet_bulb_from_hum_ratio`]. The reverse is
/// [`rel_hum_from_t_wet_bulb`]. For the idea behind the method, read about the [wet-bulb
/// thermometer](https://en.wikipedia.org/wiki/Wet-bulb_temperature) (Wikipedia).
///
/// # See also
///
/// * [`rel_hum_from_t_wet_bulb`]: reverse relation.
/// * [`t_wet_bulb_from_t_dew_point`]: dew-point input.
/// * [`crate::ip32::t_wet_bulb_from_rel_hum`]: f32 inputs and output.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetTWetBulbFromRelHum` and its docstring
///   (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#t_wet_bulb_from_rel_hum`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetTWetBulbFromRelHum and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn t_wet_bulb_from_rel_hum(t_dry_bulb: f64, rel_hum: f64, pressure: f64) -> Result<f64, Error> {
    SYSTEM.t_wet_bulb_from_rel_hum(t_dry_bulb, rel_hum, pressure)
}

/// Wet-bulb temperature from dry-bulb and dew-point temperatures and pressure.
///
/// Tells you what a wet-bulb thermometer would show, when you know the dew point. Use it when a
/// dew-point sensor is your source.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// Calculated dew-point and wet-bulb temperatures meet a solver tolerance of 1e-9 K
/// (1.8e-9 degF). The calculation always terminates.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degF. Valid from -148 to 392.
/// * `t_dew_point`: Dew-point temperature, in degF. Valid from -148 to 392.
/// * `pressure`: Total (atmospheric) pressure, in psi. The source states no range. Tested from
///   0.145 to 145. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Wet-bulb temperature, in degF.
///
/// # Usage
///
/// Find wet-bulb temperature in degF from dry bulb and dew point, both in
/// -148..=392 degF, with dew point at most dry bulb, and positive pressure in psi.
/// Use [`t_wet_bulb_from_rel_hum`] for relative humidity measurements instead.
/// No upper pressure limit is stated. Do not exchange dew point and dry bulb;
/// saturation pressure at the dew point must be below total pressure.
/// The intermediate humidity ratio is floored at 1e-7 lb/lb.
/// Use f64 here for precision; [`crate::ip32::t_wet_bulb_from_t_dew_point`] accepts f32
/// with the specification's 2-ULP rounding allowance.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if any input is NaN or infinite;
/// * `out_of_range` if either temperature is outside -148..=392 degF, pressure
///   is nonpositive, or derived vapour pressure is outside the dew-point solver's
///   range; also for a nonpositive wet-bulb equation denominator or a non-finite
///   intermediate result;
/// * `inconsistent_inputs` if dew point exceeds dry bulb, or saturation pressure
///   at the dew point is at least total pressure;
/// * `no_convergence` if either capped solver cannot meet its tolerance.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::t_wet_bulb_from_t_dew_point;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let wet_bulb = t_wet_bulb_from_t_dew_point(32.0, 32.0, 8.7)?;
///     assert!((wet_bulb - 32.0).abs() <= 2e-9);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It chains [`hum_ratio_from_t_dew_point`] and [`t_wet_bulb_from_hum_ratio`]. The reverse is
/// [`t_dew_point_from_t_wet_bulb`]. For the idea behind the method, read about the
/// [wet-bulb](https://en.wikipedia.org/wiki/Wet-bulb_temperature) (Wikipedia).
///
/// # See also
///
/// * [`t_dew_point_from_t_wet_bulb`]: reverse temperature relation.
/// * [`t_wet_bulb_from_rel_hum`]: relative humidity input.
/// * [`crate::ip32::t_wet_bulb_from_t_dew_point`]: f32 inputs and output.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetTWetBulbFromTDewPoint` and its
///   docstring (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#t_wet_bulb_from_t_dew_point`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetTWetBulbFromTDewPoint and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn t_wet_bulb_from_t_dew_point(
    t_dry_bulb: f64,
    t_dew_point: f64,
    pressure: f64,
) -> Result<f64, Error> {
    SYSTEM.t_wet_bulb_from_t_dew_point(t_dry_bulb, t_dew_point, pressure)
}

/// Vapour pressure from humidity ratio and total pressure.
///
/// Tells you the vapour pressure of the air when you know the humidity ratio and the air
/// pressure. Use it to move from a mass view to a pressure view of the water.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// # Arguments
///
/// * `hum_ratio`: Humidity ratio, mass of water per mass of dry air, in lb/lb. Valid from 0
///   upward.
/// * `pressure`: Total (atmospheric) pressure, in psi. The source states no range. Tested from
///   0.145 to 145. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Partial pressure of water vapour in moist air, in psi.
///
/// # Usage
///
/// Find vapour partial pressure in psi from nonnegative humidity ratio in
/// lb water/lb dry air and positive total pressure in psi.
/// Use [`vap_pres_from_rel_hum`] when relative humidity is known instead.
/// No upper pressure limit is stated. Do not supply specific humidity here:
/// its denominator is total moist-air mass rather than dry-air mass.
/// Ratios below 1e-7 are floored, so zero humidity ratio gives nonzero pressure.
/// Use f64 here for precision; [`crate::ip32::vap_pres_from_hum_ratio`] accepts f32
/// with the specification's 2-ULP rounding allowance.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if either input is NaN or infinite;
/// * `out_of_range` if humidity ratio is negative or total pressure is nonpositive.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::vap_pres_from_hum_ratio;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let vap_pres = vap_pres_from_hum_ratio(1e-5, 8.7)?;
///     let expected = 8.7 * 1e-5 / (0.621945 + 1e-5);
///     assert!((vap_pres - expected).abs() <= 1e-10);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It is the reverse of [`hum_ratio_from_vap_pres`]. The result feeds [`rel_hum_from_vap_pres`]
/// and [`t_dew_point_from_vap_pres`]. For the idea behind the method, read about the [humidity
/// ratio](https://en.wikipedia.org/wiki/Mixing_ratio) (Wikipedia).
///
/// # See also
///
/// * [`hum_ratio_from_vap_pres`]: reverse conversion.
/// * [`vap_pres_from_rel_hum`]: relative humidity input.
/// * [`crate::ip32::vap_pres_from_hum_ratio`]: f32 inputs and output.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetVapPresFromHumRatio` and its docstring
///   (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#vap_pres_from_hum_ratio`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetVapPresFromHumRatio and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn vap_pres_from_hum_ratio(hum_ratio: f64, pressure: f64) -> Result<f64, Error> {
    crate::system::System::vap_pres_from_hum_ratio(hum_ratio, pressure)
}

/// Partial pressure of water vapour from dry-bulb temperature and relative humidity.
///
/// Tells you how much water vapour the air holds, as a pressure, when you know the temperature
/// and the relative humidity. Use it when a sensor gives relative humidity.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degF. Valid from -148 to 392.
/// * `rel_hum`: Relative humidity, fraction, in 1. Valid from 0 to 1.
///
/// # Returns
///
/// Partial pressure of water vapour in moist air, in psi.
///
/// # Usage
///
/// Find vapour partial pressure in psi from dry bulb in -148..=392 degF
/// and relative humidity in 0..=1. Use [`vap_pres_from_t_dew_point`] if the
/// dew point is known instead. Supply a fraction, not a percentage.
/// Zero relative humidity gives zero vapour pressure; it cannot be passed
/// to [`t_dew_point_from_vap_pres`], whose lower pressure bound is positive.
/// Use f64 here for precision; [`crate::ip32::vap_pres_from_rel_hum`] accepts f32
/// with the specification's 2-ULP rounding allowance.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if either input is NaN or infinite;
/// * `out_of_range` if dry bulb is outside -148..=392 degF or relative humidity
///   is outside 0..=1.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::vap_pres_from_rel_hum;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let vap_pres = vap_pres_from_rel_hum(32.0, 0.5)?;
///     let saturation = ricemath_psychro::ip::sat_vap_pres(32.0)?;
///     assert!((vap_pres - 0.5 * saturation).abs() <= 1e-10);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It calls the saturation step of [`sat_vap_pres`]. Reverse it with [`rel_hum_from_vap_pres`].
/// To get the dew point from the result, call [`t_dew_point_from_vap_pres`]. To get a mass of
/// water, call [`hum_ratio_from_vap_pres`]. For the idea behind the method, read about the
/// [Relative humidity](https://en.wikipedia.org/wiki/Relative_humidity) (Wikipedia).
///
/// # See also
///
/// * [`rel_hum_from_vap_pres`]: reverse relation.
/// * [`vap_pres_from_t_dew_point`]: dew-point input.
/// * [`crate::ip32::vap_pres_from_rel_hum`]: f32 inputs and output.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetVapPresFromRelHum` and its docstring
///   (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#vap_pres_from_rel_hum`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetVapPresFromRelHum and its docstring;
///   read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn vap_pres_from_rel_hum(t_dry_bulb: f64, rel_hum: f64) -> Result<f64, Error> {
    SYSTEM.vap_pres_from_rel_hum(t_dry_bulb, rel_hum)
}

/// Vapour pressure from dew-point temperature (the saturation pressure at the dew point).
///
/// Tells you how much water vapour the air holds when you know its dew point. Use it when a
/// dew-point sensor is your source.
///
/// # Arguments
///
/// * `t_dew_point`: Dew-point temperature, in degF. Valid from -148 to 392.
///
/// # Returns
///
/// Partial pressure of water vapour in moist air, in psi.
///
/// # Usage
///
/// Find vapour partial pressure in psi from dew point in -148..=392 degF.
/// Use [`vap_pres_from_rel_hum`] when dry bulb and relative humidity are known.
/// Do not substitute dry bulb for dew point: that gives saturation pressure
/// at the dry bulb. Below the triple point (32.018 degF), the ice equation is used.
/// Use f64 here for precision; [`crate::ip32::vap_pres_from_t_dew_point`] accepts f32
/// with the specification's 2-ULP rounding allowance.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if dew point is NaN or infinite;
/// * `out_of_range` if dew point is outside -148..=392 degF.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::vap_pres_from_t_dew_point;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let vap_pres = vap_pres_from_t_dew_point(32.0)?;
///     let saturation = ricemath_psychro::ip::sat_vap_pres(32.0)?;
///     assert!((vap_pres - saturation).abs() <= 1e-10);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It reuses the formula of [`sat_vap_pres`] at the dew point. The reverse step is
/// [`t_dew_point_from_vap_pres`]. To get a humidity ratio at once, call
/// [`hum_ratio_from_t_dew_point`]. For the idea behind the method, read about the [dew
/// point](https://en.wikipedia.org/wiki/Dew_point) (Wikipedia).
///
/// # See also
///
/// * [`t_dew_point_from_vap_pres`]: inverse with a dry-bulb cap.
/// * [`sat_vap_pres`]: saturation pressure at dry bulb.
/// * [`crate::ip32::vap_pres_from_t_dew_point`]: f32 inputs and output.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetVapPresFromTDewPoint` and its docstring
///   (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#vap_pres_from_t_dew_point`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetVapPresFromTDewPoint and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn vap_pres_from_t_dew_point(t_dew_point: f64) -> Result<f64, Error> {
    SYSTEM.vap_pres_from_t_dew_point(t_dew_point)
}

/// Vapour pressure deficit: saturation pressure minus actual vapour pressure.
///
/// Tells you how much more water vapour the air could still take. Use it for plants, drying and
/// other work where dryness of the air matters.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degF. Valid from -148 to 392.
/// * `hum_ratio`: Humidity ratio, mass of water per mass of dry air, in lb/lb. Valid from 0
///   upward.
/// * `pressure`: Total (atmospheric) pressure, in psi. The source states no range. Tested from
///   0.145 to 145. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Vapour pressure deficit, in psi.
///
/// # Usage
///
/// Find saturation minus actual vapour pressure in psi from dry bulb in
/// -148..=392 degF, nonnegative humidity ratio in lb/lb, and positive pressure
/// in psi. Use [`vap_pres_from_hum_ratio`] for actual vapour pressure alone.
/// No upper pressure limit is stated. Humidity ratio is floored at 1e-7 lb/lb.
/// Supersaturated inputs can give a negative deficit; do not interpret this
/// as relative humidity or pass a percentage as the humidity ratio.
/// Use f64 here for precision; [`crate::ip32::vapor_pressure_deficit`] accepts f32
/// with the specification's 2-ULP rounding allowance.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if any input is NaN or infinite;
/// * `out_of_range` if dry bulb is outside -148..=392 degF, humidity ratio is
///   negative, pressure is nonpositive, or an intermediate calculation or result
///   is non-finite (reported against `pressure`).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip::vapor_pressure_deficit;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let ratio = ricemath_psychro::ip::sat_hum_ratio(32.0, 8.7)?;
///     let deficit = vapor_pressure_deficit(32.0, ratio, 8.7)?;
///     assert!(deficit.abs() <= 1e-10);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It combines [`sat_vap_pres`] and [`rel_hum_from_hum_ratio`]. If you have a sensor of relative
/// humidity, find the humidity ratio first with [`hum_ratio_from_rel_hum`]. For the idea behind
/// the method, read about the [vapour-pressure
/// deficit](https://en.wikipedia.org/wiki/Vapour-pressure_deficit) (Wikipedia).
///
/// # See also
///
/// * [`vap_pres_from_hum_ratio`]: actual vapour pressure.
/// * [`degree_of_saturation`]: ratio of actual to saturated humidity ratio.
/// * [`crate::ip32::vapor_pressure_deficit`]: f32 inputs and output.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetVaporPressureDeficit` and its docstring
///   (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: Oke, T. R., Boundary Layer Climates (1987). Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#vapor_pressure_deficit`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetVaporPressureDeficit and its
///   docstring; read directly.
/// * Oke, T. R. (1987), Boundary Layer Climates; missing; not read.
pub fn vapor_pressure_deficit(
    t_dry_bulb: f64,
    hum_ratio: f64,
    pressure: f64,
) -> Result<f64, Error> {
    SYSTEM.vapor_pressure_deficit(t_dry_bulb, hum_ratio, pressure)
}

// ---- numbers with an uncertainty (the `_u` and `_propagate` forms) ------------------------------
crate::uncertain::define_u_functions!(f64, crate::system::IP, "ip");
crate::uncertain::scalar_u!(
    f64,
    crate::system::IP,
    "ip",
    t_fahrenheit_from_t_rankine,
    t_fahrenheit_from_t_rankine_u,
    t_fahrenheit_from_t_rankine_propagate,
    [t_rankine]
);
crate::uncertain::scalar_u!(
    f64,
    crate::system::IP,
    "ip",
    t_rankine_from_t_fahrenheit,
    t_rankine_from_t_fahrenheit_u,
    t_rankine_from_t_fahrenheit_propagate,
    [t_fahrenheit]
);
