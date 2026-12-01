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
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// The root is found by bisection to a bracket of 1e-14 (degF), which meets the solver tolerance of
/// 1e-09 K of the specification.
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
pub fn calc_from_rel_hum(t_dry_bulb: f64, rel_hum: f64, pressure: f64) -> Result<MoistAir, Error> {
    SYSTEM.calc_from_rel_hum(t_dry_bulb, rel_hum, pressure)
}

/// All main properties from dry-bulb temperature, dew-point temperature and pressure.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// The root is found by bisection to a bracket of 1e-14 (degF), which meets the solver tolerance of
/// 1e-09 K of the specification.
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
pub fn calc_from_t_dew_point(
    t_dry_bulb: f64,
    t_dew_point: f64,
    pressure: f64,
) -> Result<MoistAir, Error> {
    SYSTEM.calc_from_t_dew_point(t_dry_bulb, t_dew_point, pressure)
}

/// All main properties from dry-bulb temperature, wet-bulb temperature and pressure.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// The root is found by bisection to a bracket of 1e-14 (degF), which meets the solver tolerance of
/// 1e-09 K of the specification.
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
/// A [`MoistAir`] state with the fields `hum_ratio` (lb/lb), `t_dew_point` (degF),
/// `rel_hum` (1), `vap_pres` (psi), `moist_air_enthalpy` (Btu/lb), `moist_air_volume` (ft3/lb),
/// `degree_of_saturation` (1). The field `t_wet_bulb` holds the input value.
///
/// # Usage
///
/// Use with psychrometer readings (dry and wet bulb) when you need several properties at once;
/// with a dew point or relative humidity instead, use the sibling `calc_from_*`.
/// Inputs: temperatures in degF (`t_wet_bulb` -148 to 392), `pressure` in psi (above 0).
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
pub fn calc_from_t_wet_bulb(
    t_dry_bulb: f64,
    t_wet_bulb: f64,
    pressure: f64,
) -> Result<MoistAir, Error> {
    SYSTEM.calc_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure)
}

/// Degree of saturation: humidity ratio over the humidity ratio of saturated air at the same temperature and pressure.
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
/// * ASHRAE Handbook - Fundamentals (2009), ch. 1, ch. 1 eqn 12 (read: via; as cited by
///   `PsychroLib` in the docstring of `GetDegreeOfSaturation`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn degree_of_saturation(t_dry_bulb: f64, hum_ratio: f64, pressure: f64) -> Result<f64, Error> {
    SYSTEM.degree_of_saturation(t_dry_bulb, hum_ratio, pressure)
}

/// Density of dry air from dry-bulb temperature and pressure.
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
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, ch. 1 (notes eqn 14 and 1) (read: via; as
///   cited by `PsychroLib` in the docstring of `GetDryAirDensity`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn dry_air_density(t_dry_bulb: f64, pressure: f64) -> Result<f64, Error> {
    SYSTEM.dry_air_density(t_dry_bulb, pressure)
}

/// Enthalpy of dry air from dry-bulb temperature.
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
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, eqn 28 (read: via; as cited by `PsychroLib` in
///   the docstring of `GetDryAirEnthalpy`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn dry_air_enthalpy(t_dry_bulb: f64) -> Result<f64, Error> {
    SYSTEM.dry_air_enthalpy(t_dry_bulb)
}

/// Specific volume of dry air from dry-bulb temperature and pressure.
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
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, ch. 1 (notes eqn 14 and 1) (read: via; as
///   cited by `PsychroLib` in the docstring of `GetDryAirVolume`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn dry_air_volume(t_dry_bulb: f64, pressure: f64) -> Result<f64, Error> {
    SYSTEM.dry_air_volume(t_dry_bulb, pressure)
}

/// Humidity ratio from moist-air enthalpy and dry-bulb temperature.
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
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, eqn 30 solved for humidity ratio (read: via;
///   as cited by `PsychroLib` in the docstring of `GetHumRatioFromEnthalpyAndTDryBulb`; the book was
///   not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn hum_ratio_from_enthalpy_and_t_dry_bulb(
    enthalpy: f64,
    t_dry_bulb: f64,
) -> Result<f64, Error> {
    SYSTEM.hum_ratio_from_enthalpy_and_t_dry_bulb(enthalpy, t_dry_bulb)
}

/// Humidity ratio from dry-bulb temperature, relative humidity and pressure.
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
///   is outside -148 to 392;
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
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, ch. 1 (read: via; as cited by `PsychroLib` in
///   the docstring of `GetHumRatioFromRelHum`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn hum_ratio_from_rel_hum(t_dry_bulb: f64, rel_hum: f64, pressure: f64) -> Result<f64, Error> {
    SYSTEM.hum_ratio_from_rel_hum(t_dry_bulb, rel_hum, pressure)
}

/// Humidity ratio from specific humidity.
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
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, eqn 9b solved for humidity ratio (read: via;
///   as cited by `PsychroLib` in the docstring of `GetHumRatioFromSpecificHum`; the book was not
///   read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn hum_ratio_from_specific_hum(specific_hum: f64) -> Result<f64, Error> {
    SYSTEM.hum_ratio_from_specific_hum(specific_hum)
}

/// Humidity ratio from dew-point temperature and pressure.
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
/// * `out_of_range` if `pressure` is zero or below, or `t_dew_point` is outside -148 to 392;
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
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, eqn 13 (read: via; as cited by `PsychroLib` in
///   the docstring of `GetHumRatioFromTDewPoint`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn hum_ratio_from_t_dew_point(t_dew_point: f64, pressure: f64) -> Result<f64, Error> {
    SYSTEM.hum_ratio_from_t_dew_point(t_dew_point, pressure)
}

/// Humidity ratio from dry-bulb and wet-bulb temperatures and pressure.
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
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, eqn 33 and 35 (read: via; as cited by
///   `PsychroLib` in the docstring of `GetHumRatioFromTWetBulb`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn hum_ratio_from_t_wet_bulb(
    t_dry_bulb: f64,
    t_wet_bulb: f64,
    pressure: f64,
) -> Result<f64, Error> {
    SYSTEM.hum_ratio_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure)
}

/// Humidity ratio from vapour pressure and total pressure.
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
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, eqn 20 (read: via; as cited by `PsychroLib` in
///   the docstring of `GetHumRatioFromVapPres`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn hum_ratio_from_vap_pres(vap_pres: f64, pressure: f64) -> Result<f64, Error> {
    SYSTEM.hum_ratio_from_vap_pres(vap_pres, pressure)
}

/// Density of moist air: mass of dry air plus water per volume.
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
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, eqn 11 (read: via; as cited by `PsychroLib` in
///   the docstring of `GetMoistAirDensity`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn moist_air_density(t_dry_bulb: f64, hum_ratio: f64, pressure: f64) -> Result<f64, Error> {
    SYSTEM.moist_air_density(t_dry_bulb, hum_ratio, pressure)
}

/// Enthalpy of moist air per mass of dry air.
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
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, eqn 30 (read: via; as cited by `PsychroLib` in
///   the docstring of `GetMoistAirEnthalpy`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn moist_air_enthalpy(t_dry_bulb: f64, hum_ratio: f64) -> Result<f64, Error> {
    SYSTEM.moist_air_enthalpy(t_dry_bulb, hum_ratio)
}

/// Specific volume of moist air per mass of dry air.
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
/// Specific volume of moist air per mass of dry air, in ft3/lb.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if an input is outside the range given above;
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip;
///
/// let moist_air_volume = ip::moist_air_volume(-76.0, 1e-05, 8.7)?;
/// assert!((moist_air_volume - (16.33870019887442_f64)).abs() <= 1e-9 * (16.33870019887442_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetMoistAirVolume` and its docstring
///   (read: direct)
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, eqn 26 (read: via; as cited by `PsychroLib` in
///   the docstring of `GetMoistAirVolume`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn moist_air_volume(t_dry_bulb: f64, hum_ratio: f64, pressure: f64) -> Result<f64, Error> {
    SYSTEM.moist_air_volume(t_dry_bulb, hum_ratio, pressure)
}

/// Relative humidity from dry-bulb temperature, humidity ratio and pressure.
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
/// Relative humidity, fraction, in 1.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if an input is outside the range given above;
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip;
///
/// let rel_hum = ip::rel_hum_from_hum_ratio(-76.0, 1e-05, 8.7)?;
/// assert!((rel_hum - (0.8916278902088597_f64)).abs() <= 1e-9 * (0.8916278902088597_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetRelHumFromHumRatio` and its docstring
///   (read: direct)
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, ch. 1 (read: via; as cited by `PsychroLib` in
///   the docstring of `GetRelHumFromHumRatio`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn rel_hum_from_hum_ratio(
    t_dry_bulb: f64,
    hum_ratio: f64,
    pressure: f64,
) -> Result<f64, Error> {
    SYSTEM.rel_hum_from_hum_ratio(t_dry_bulb, hum_ratio, pressure)
}

/// Relative humidity from dry-bulb and dew-point temperatures.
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
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if an input is outside the range given above;
/// * `inconsistent_inputs` if the inputs cannot describe one state of moist air (for example a
///   wet-bulb or dew-point temperature above the dry-bulb temperature, or a vapour pressure that
///   is not below the total pressure);
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip;
///
/// let rel_hum = ip::rel_hum_from_t_dew_point(-76.0, -94.0)?;
/// assert!((rel_hum - (0.24202782860760655_f64)).abs() <= 1e-9 * (0.24202782860760655_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetRelHumFromTDewPoint` and its docstring
///   (read: direct)
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, eqn 22 (read: via; as cited by `PsychroLib` in
///   the docstring of `GetRelHumFromTDewPoint`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn rel_hum_from_t_dew_point(t_dry_bulb: f64, t_dew_point: f64) -> Result<f64, Error> {
    SYSTEM.rel_hum_from_t_dew_point(t_dry_bulb, t_dew_point)
}

/// Relative humidity from dry-bulb and wet-bulb temperatures and pressure.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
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
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if an input is outside the range given above;
/// * `inconsistent_inputs` if the inputs cannot describe one state of moist air (for example a
///   wet-bulb or dew-point temperature above the dry-bulb temperature, or a vapour pressure that
///   is not below the total pressure);
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip;
///
/// let rel_hum = ip::rel_hum_from_t_wet_bulb(-76.0, -85.0, 8.7)?;
/// assert!((rel_hum - (0.008916420829665693_f64)).abs() <= 1e-9 * (0.008916420829665693_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetRelHumFromTWetBulb` and its docstring
///   (read: direct)
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, ch. 1 (read: via; as cited by `PsychroLib` in
///   the docstring of `GetRelHumFromTWetBulb`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn rel_hum_from_t_wet_bulb(
    t_dry_bulb: f64,
    t_wet_bulb: f64,
    pressure: f64,
) -> Result<f64, Error> {
    SYSTEM.rel_hum_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure)
}

/// Relative humidity from dry-bulb temperature and vapour pressure.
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
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if an input is outside the range given above;
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip;
///
/// let rel_hum = ip::rel_hum_from_vap_pres(-76.0, 0.001)?;
/// assert!((rel_hum - (6.374165798331624_f64)).abs() <= 1e-9 * (6.374165798331624_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetRelHumFromVapPres` and its docstring
///   (read: direct)
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, eqn 12 and 22 (read: via; as cited by
///   `PsychroLib` in the docstring of `GetRelHumFromVapPres`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn rel_hum_from_vap_pres(t_dry_bulb: f64, vap_pres: f64) -> Result<f64, Error> {
    SYSTEM.rel_hum_from_vap_pres(t_dry_bulb, vap_pres)
}

/// Enthalpy of saturated air from dry-bulb temperature and pressure.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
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
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if an input is outside the range given above;
/// * `inconsistent_inputs` if the inputs cannot describe one state of moist air (for example a
///   wet-bulb or dew-point temperature above the dry-bulb temperature, or a vapour pressure that
///   is not below the total pressure);
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip;
///
/// let sat_air_enthalpy = ip::sat_air_enthalpy(-76.0, 8.7)?;
/// assert!((sat_air_enthalpy - (-18.228478848420874_f64)).abs() <= 1e-9 * (-18.228478848420874_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetSatAirEnthalpy` and its docstring
///   (read: direct)
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, ch. 1 (read: via; as cited by `PsychroLib` in
///   the docstring of `GetSatAirEnthalpy`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn sat_air_enthalpy(t_dry_bulb: f64, pressure: f64) -> Result<f64, Error> {
    SYSTEM.sat_air_enthalpy(t_dry_bulb, pressure)
}

/// Humidity ratio of saturated air from dry-bulb temperature and pressure.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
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
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if an input is outside the range given above;
/// * `inconsistent_inputs` if the inputs cannot describe one state of moist air (for example a
///   wet-bulb or dew-point temperature above the dry-bulb temperature, or a vapour pressure that
///   is not below the total pressure);
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip;
///
/// let sat_hum_ratio = ip::sat_hum_ratio(-76.0, 8.7)?;
/// assert!((sat_hum_ratio - (1.1215462921730642e-05_f64)).abs() <= 1e-9 * (1.1215462921730642e-05_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetSatHumRatio` and its docstring (read:
///   direct)
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, eqn 36 solved for W (read: via; as cited by
///   `PsychroLib` in the docstring of `GetSatHumRatio`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn sat_hum_ratio(t_dry_bulb: f64, pressure: f64) -> Result<f64, Error> {
    SYSTEM.sat_hum_ratio(t_dry_bulb, pressure)
}

/// Saturation vapour pressure of water over ice or liquid water, from dry-bulb temperature.
///
/// The saturation pressure switches from the ice equation to the liquid-water equation at the
/// triple point; the two do not meet exactly (a step of about 6e-9 relative in SI).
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
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if an input is outside the range given above;
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip;
///
/// let sat_vap_pres = ip::sat_vap_pres(-76.0)?;
/// assert!((sat_vap_pres - (0.00015688327408454612_f64)).abs() <= 1e-9 * (0.00015688327408454612_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetSatVapPres` and its docstring (read:
///   direct)
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, eqn 5 and 6 (read: via; as cited by `PsychroLib`
///   in the docstring of `GetSatVapPres`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn sat_vap_pres(t_dry_bulb: f64) -> Result<f64, Error> {
    SYSTEM.sat_vap_pres(t_dry_bulb)
}

/// Sea-level pressure from station pressure, altitude and dry-bulb temperature.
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
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if an input is outside the range given above;
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip;
///
/// let sea_level_pressure = ip::sea_level_pressure(13.1, -1000.0, -76.0)?;
/// assert!((sea_level_pressure - (12.472522318077887_f64)).abs() <= 1e-9 * (12.472522318077887_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetSeaLevelPressure` and its docstring
///   (read: direct)
/// * Hess SL, Introduction to theoretical meteorology, Holt Rinehart and Winston, NY 1959, and
///   Stull RB, Meteorology for scientists and engineers, 2nd edition, as named in the `PsychroLib`
///   docstring, ch. 6.5; Stull ch. 1 (read: via; as cited by `PsychroLib` in the docstring of
///   `GetSeaLevelPressure`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn sea_level_pressure(
    station_pressure: f64,
    altitude: f64,
    t_dry_bulb: f64,
) -> Result<f64, Error> {
    SYSTEM.sea_level_pressure(station_pressure, altitude, t_dry_bulb)
}

/// Specific humidity (water per mass of moist air) from humidity ratio.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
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
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if an input is outside the range given above;
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip;
///
/// let specific_hum = ip::specific_hum_from_hum_ratio(1e-05)?;
/// assert!((specific_hum - (9.99990000099999e-06_f64)).abs() <= 1e-9 * (9.99990000099999e-06_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetSpecificHumFromHumRatio` and its
///   docstring (read: direct)
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, eqn 9b (read: via; as cited by `PsychroLib` in
///   the docstring of `GetSpecificHumFromHumRatio`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn specific_hum_from_hum_ratio(hum_ratio: f64) -> Result<f64, Error> {
    SYSTEM.specific_hum_from_hum_ratio(hum_ratio)
}

/// Pressure of the standard atmosphere at an altitude.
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
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if an input is outside the range given above;
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip;
///
/// let standard_atm_pressure = ip::standard_atm_pressure(-1000.0)?;
/// assert!((standard_atm_pressure - (15.234888642683485_f64)).abs() <= 1e-9 * (15.234888642683485_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetStandardAtmPressure` and its docstring
///   (read: direct)
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, eqn 3 (read: via; as cited by `PsychroLib` in
///   the docstring of `GetStandardAtmPressure`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn standard_atm_pressure(altitude: f64) -> Result<f64, Error> {
    SYSTEM.standard_atm_pressure(altitude)
}

/// Temperature of the standard atmosphere at an altitude.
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
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if an input is outside the range given above;
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip;
///
/// let standard_atm_temperature = ip::standard_atm_temperature(-1000.0)?;
/// assert!((standard_atm_temperature - (62.5662_f64)).abs() <= 1e-9 * (62.5662_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetStandardAtmTemperature` and its
///   docstring (read: direct)
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, eqn 4 (read: via; as cited by `PsychroLib` in
///   the docstring of `GetStandardAtmTemperature`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn standard_atm_temperature(altitude: f64) -> Result<f64, Error> {
    SYSTEM.standard_atm_temperature(altitude)
}

/// Station pressure from sea-level pressure, altitude and dry-bulb temperature (inverse of `sea_level_pressure`).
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
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if an input is outside the range given above;
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip;
///
/// let station_pressure = ip::station_pressure(13.1, -1000.0, -76.0)?;
/// assert!((station_pressure - (13.759045333698502_f64)).abs() <= 1e-9 * (13.759045333698502_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetStationPressure` and its docstring
///   (read: direct)
/// * Hess SL, Introduction to theoretical meteorology, Holt Rinehart and Winston, NY 1959, and
///   Stull RB, Meteorology for scientists and engineers, 2nd edition, as named in the `PsychroLib`
///   docstring, see `GetSeaLevelPressure` (read: via; as cited by `PsychroLib` in the docstring of
///   `GetStationPressure`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn station_pressure(
    sea_level_pressure: f64,
    altitude: f64,
    t_dry_bulb: f64,
) -> Result<f64, Error> {
    SYSTEM.station_pressure(sea_level_pressure, altitude, t_dry_bulb)
}

/// Dew-point temperature from dry-bulb temperature, humidity ratio and pressure.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// The root is found by bisection to a bracket of 1e-14 (degF), which meets the solver tolerance of
/// 1e-09 K of the specification.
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
/// Dew-point temperature, in degF.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if an input is outside the range given above;
/// * `no_convergence` if the solver ends without meeting its tolerance (it always ends: the
///   iteration is capped).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip;
///
/// let t_dew_point = ip::t_dew_point_from_hum_ratio(-76.0, 1e-05, 8.7)?;
/// assert!((t_dew_point - (-77.5204071711928_f64)).abs() <= 1e-9 * (-77.5204071711928_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetTDewPointFromHumRatio` and its
///   docstring (read: direct)
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, ch. 1 (read: via; as cited by `PsychroLib` in
///   the docstring of `GetTDewPointFromHumRatio`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn t_dew_point_from_hum_ratio(
    t_dry_bulb: f64,
    hum_ratio: f64,
    pressure: f64,
) -> Result<f64, Error> {
    SYSTEM.t_dew_point_from_hum_ratio(t_dry_bulb, hum_ratio, pressure)
}

/// Dew-point temperature from dry-bulb temperature and relative humidity.
///
/// The root is found by bisection to a bracket of 1e-14 (degF), which meets the solver tolerance of
/// 1e-09 K of the specification.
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
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if an input is outside the range given above;
/// * `no_convergence` if the solver ends without meeting its tolerance (it always ends: the
///   iteration is capped).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip;
///
/// let t_dew_point = ip::t_dew_point_from_rel_hum(-76.0, 0.05)?;
/// assert!((t_dew_point - (-112.14074387189757_f64)).abs() <= 1e-9 * (-112.14074387189757_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetTDewPointFromRelHum` and its docstring
///   (read: direct)
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, ch. 1 (read: via; as cited by `PsychroLib` in
///   the docstring of `GetTDewPointFromRelHum`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn t_dew_point_from_rel_hum(t_dry_bulb: f64, rel_hum: f64) -> Result<f64, Error> {
    SYSTEM.t_dew_point_from_rel_hum(t_dry_bulb, rel_hum)
}

/// Dew-point temperature from dry-bulb and wet-bulb temperatures and pressure.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// The root is found by bisection to a bracket of 1e-14 (degF), which meets the solver tolerance of
/// 1e-09 K of the specification.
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
/// Dew-point temperature, in degF.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if an input is outside the range given above;
/// * `inconsistent_inputs` if the inputs cannot describe one state of moist air (for example a
///   wet-bulb or dew-point temperature above the dry-bulb temperature, or a vapour pressure that
///   is not below the total pressure);
/// * `no_convergence` if the solver ends without meeting its tolerance (it always ends: the
///   iteration is capped).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip;
///
/// let t_dew_point = ip::t_dew_point_from_t_wet_bulb(-76.0, -85.0, 8.7)?;
/// assert!((t_dew_point - (-130.03989117484102_f64)).abs() <= 1e-9 * (-130.03989117484102_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetTDewPointFromTWetBulb` and its
///   docstring (read: direct)
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, ch. 1 (read: via; as cited by `PsychroLib` in
///   the docstring of `GetTDewPointFromTWetBulb`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn t_dew_point_from_t_wet_bulb(
    t_dry_bulb: f64,
    t_wet_bulb: f64,
    pressure: f64,
) -> Result<f64, Error> {
    SYSTEM.t_dew_point_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure)
}

/// Dew-point temperature from vapour pressure, by inverting eqn 5 and 6.
///
/// The root is found by bisection to a bracket of 1e-14 (degF), which meets the solver tolerance of
/// 1e-09 K of the specification.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degF. The source states no range. Tested from -148 to
///   392.
/// * `vap_pres`: Partial pressure of water vapour in moist air, in psi. Valid from 2.03793e-07 to
///   225.544.
///
/// # Returns
///
/// Dew-point temperature, in degF.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if an input is outside the range given above;
/// * `no_convergence` if the solver ends without meeting its tolerance (it always ends: the
///   iteration is capped).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip;
///
/// let t_dew_point = ip::t_dew_point_from_vap_pres(-76.0, 0.001)?;
/// assert!((t_dew_point - (-76.0_f64)).abs() <= 1e-9 * (-76.0_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetTDewPointFromVapPres` and its docstring
///   (read: direct)
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, eqn 5 and 6 inverted (read: via; as cited by
///   `PsychroLib` in the docstring of `GetTDewPointFromVapPres`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn t_dew_point_from_vap_pres(t_dry_bulb: f64, vap_pres: f64) -> Result<f64, Error> {
    SYSTEM.t_dew_point_from_vap_pres(t_dry_bulb, vap_pres)
}

/// Dry-bulb temperature from moist-air enthalpy and humidity ratio.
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
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if an input is outside the range given above;
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip;
///
/// let t_dry_bulb = ip::t_dry_bulb_from_enthalpy_and_hum_ratio(-5.0, 1e-05)?;
/// assert!((t_dry_bulb - (-20.87715543929104_f64)).abs() <= 1e-9 * (-20.87715543929104_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetTDryBulbFromEnthalpyAndHumRatio` and
///   its docstring (read: direct)
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, eqn 30 solved for temperature (read: via; as
///   cited by `PsychroLib` in the docstring of `GetTDryBulbFromEnthalpyAndHumRatio`; the book was not
///   read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn t_dry_bulb_from_enthalpy_and_hum_ratio(enthalpy: f64, hum_ratio: f64) -> Result<f64, Error> {
    SYSTEM.t_dry_bulb_from_enthalpy_and_hum_ratio(enthalpy, hum_ratio)
}

/// Dry-bulb temperature from moist-air specific volume, humidity ratio and pressure.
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
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if an input is outside the range given above;
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip;
///
/// let t_dry_bulb = ip::t_dry_bulb_from_moist_air_volume_and_hum_ratio(13.0, 1e-05, 8.7)?;
/// assert!((t_dry_bulb - (-154.40030661621384_f64)).abs() <= 1e-9 * (-154.40030661621384_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetTDryBulbFromMoistAirVolumeAndHumRatio`
///   and its docstring (read: direct)
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, eqn 26 solved for temperature (read: via; as
///   cited by `PsychroLib` in the docstring of `GetTDryBulbFromMoistAirVolumeAndHumRatio`; the book
///   was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn t_dry_bulb_from_moist_air_volume_and_hum_ratio(
    volume: f64,
    hum_ratio: f64,
    pressure: f64,
) -> Result<f64, Error> {
    SYSTEM.t_dry_bulb_from_moist_air_volume_and_hum_ratio(volume, hum_ratio, pressure)
}

/// Convert a temperature from degrees Rankine to degrees Fahrenheit.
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
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if an input is outside the range given above;
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip;
///
/// let t_fahrenheit = ip::t_fahrenheit_from_t_rankine(419.67)?;
/// assert!((t_fahrenheit - (-39.999999999999986_f64)).abs() <= 1e-9 * (-39.999999999999986_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetTFahrenheitFromTRankine` and its
///   docstring (read: direct)
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, ch. 1 section 3 (read: via; as cited by
///   `PsychroLib` in the docstring of `GetTFahrenheitFromTRankine`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn t_fahrenheit_from_t_rankine(t_rankine: f64) -> Result<f64, Error> {
    crate::system::shift("t_rankine", t_rankine, -459.67)
}

/// Convert a temperature from degrees Fahrenheit to degrees Rankine.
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
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if an input is outside the range given above;
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip;
///
/// let t_rankine = ip::t_rankine_from_t_fahrenheit(-40.0)?;
/// assert!((t_rankine - (419.67_f64)).abs() <= 1e-9 * (419.67_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetTRankineFromTFahrenheit` and its
///   docstring (read: direct)
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, ch. 1 section 3 (read: via; as cited by
///   `PsychroLib` in the docstring of `GetTRankineFromTFahrenheit`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn t_rankine_from_t_fahrenheit(t_fahrenheit: f64) -> Result<f64, Error> {
    crate::system::shift("t_fahrenheit", t_fahrenheit, 459.67)
}

/// Wet-bulb temperature from dry-bulb temperature, humidity ratio and pressure, by solving eqn 33 and 35.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// The root is found by bisection to a bracket of 1e-14 (degF), which meets the solver tolerance of
/// 1e-09 K of the specification.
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
/// Wet-bulb temperature, in degF.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if an input is outside the range given above;
/// * `no_convergence` if the solver ends without meeting its tolerance (it always ends: the
///   iteration is capped).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip;
///
/// let t_wet_bulb = ip::t_wet_bulb_from_hum_ratio(-76.0, 1e-05, 8.7)?;
/// assert!((t_wet_bulb - (-76.00618001580878_f64)).abs() <= 1e-9 * (-76.00618001580878_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetTWetBulbFromHumRatio` and its docstring
///   (read: direct)
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, eqn 33 and 35 solved for t* (read: via; as
///   cited by `PsychroLib` in the docstring of `GetTWetBulbFromHumRatio`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn t_wet_bulb_from_hum_ratio(
    t_dry_bulb: f64,
    hum_ratio: f64,
    pressure: f64,
) -> Result<f64, Error> {
    SYSTEM.t_wet_bulb_from_hum_ratio(t_dry_bulb, hum_ratio, pressure)
}

/// Wet-bulb temperature from dry-bulb temperature, relative humidity and pressure.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// The root is found by bisection to a bracket of 1e-14 (degF), which meets the solver tolerance of
/// 1e-09 K of the specification.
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
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if an input is outside the range given above;
/// * `no_convergence` if the solver ends without meeting its tolerance (it always ends: the
///   iteration is capped).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip;
///
/// let t_wet_bulb = ip::t_wet_bulb_from_rel_hum(-76.0, 0.05, 8.7)?;
/// assert!((t_wet_bulb - (-76.0540653228429_f64)).abs() <= 1e-9 * (-76.0540653228429_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetTWetBulbFromRelHum` and its docstring
///   (read: direct)
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, ch. 1 (read: via; as cited by `PsychroLib` in
///   the docstring of `GetTWetBulbFromRelHum`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn t_wet_bulb_from_rel_hum(t_dry_bulb: f64, rel_hum: f64, pressure: f64) -> Result<f64, Error> {
    SYSTEM.t_wet_bulb_from_rel_hum(t_dry_bulb, rel_hum, pressure)
}

/// Wet-bulb temperature from dry-bulb and dew-point temperatures and pressure.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// The root is found by bisection to a bracket of 1e-14 (degF), which meets the solver tolerance of
/// 1e-09 K of the specification.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degF. The source states no range. Tested from -148 to
///   392.
/// * `t_dew_point`: Dew-point temperature, in degF. Valid from -148 to 392.
/// * `pressure`: Total (atmospheric) pressure, in psi. The source states no range. Tested from
///   0.145 to 145. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Wet-bulb temperature, in degF.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if an input is outside the range given above;
/// * `inconsistent_inputs` if the inputs cannot describe one state of moist air (for example a
///   wet-bulb or dew-point temperature above the dry-bulb temperature, or a vapour pressure that
///   is not below the total pressure);
/// * `no_convergence` if the solver ends without meeting its tolerance (it always ends: the
///   iteration is capped).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip;
///
/// let t_wet_bulb = ip::t_wet_bulb_from_t_dew_point(-76.0, -94.0, 8.7)?;
/// assert!((t_wet_bulb - (-76.04313960610942_f64)).abs() <= 1e-9 * (-76.04313960610942_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetTWetBulbFromTDewPoint` and its
///   docstring (read: direct)
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, ch. 1 (read: via; as cited by `PsychroLib` in
///   the docstring of `GetTWetBulbFromTDewPoint`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn t_wet_bulb_from_t_dew_point(
    t_dry_bulb: f64,
    t_dew_point: f64,
    pressure: f64,
) -> Result<f64, Error> {
    SYSTEM.t_wet_bulb_from_t_dew_point(t_dry_bulb, t_dew_point, pressure)
}

/// Vapour pressure from humidity ratio and total pressure.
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
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if an input is outside the range given above;
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip;
///
/// let vap_pres = ip::vap_pres_from_hum_ratio(1e-05, 8.7)?;
/// assert!((vap_pres - (0.00013988150268106212_f64)).abs() <= 1e-9 * (0.00013988150268106212_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetVapPresFromHumRatio` and its docstring
///   (read: direct)
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, eqn 20 solved for pw (read: via; as cited by
///   `PsychroLib` in the docstring of `GetVapPresFromHumRatio`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn vap_pres_from_hum_ratio(hum_ratio: f64, pressure: f64) -> Result<f64, Error> {
    SYSTEM.vap_pres_from_hum_ratio(hum_ratio, pressure)
}

/// Partial pressure of water vapour from dry-bulb temperature and relative humidity.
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
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if an input is outside the range given above;
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip;
///
/// let vap_pres = ip::vap_pres_from_rel_hum(-76.0, 0.05)?;
/// assert!((vap_pres - (7.844163704227308e-06_f64)).abs() <= 1e-9 * (7.844163704227308e-06_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetVapPresFromRelHum` and its docstring
///   (read: direct)
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, eqn 12 and 22 (read: via; as cited by
///   `PsychroLib` in the docstring of `GetVapPresFromRelHum`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn vap_pres_from_rel_hum(t_dry_bulb: f64, rel_hum: f64) -> Result<f64, Error> {
    SYSTEM.vap_pres_from_rel_hum(t_dry_bulb, rel_hum)
}

/// Vapour pressure from dew-point temperature (the saturation pressure at the dew point).
///
/// # Arguments
///
/// * `t_dew_point`: Dew-point temperature, in degF. Valid from -148 to 392.
///
/// # Returns
///
/// Partial pressure of water vapour in moist air, in psi.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if an input is outside the range given above;
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip;
///
/// let vap_pres = ip::vap_pres_from_t_dew_point(-94.0)?;
/// assert!((vap_pres - (3.7970118171534695e-05_f64)).abs() <= 1e-9 * (3.7970118171534695e-05_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetVapPresFromTDewPoint` and its docstring
///   (read: direct)
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, eqn 36 (read: via; as cited by `PsychroLib` in
///   the docstring of `GetVapPresFromTDewPoint`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn vap_pres_from_t_dew_point(t_dew_point: f64) -> Result<f64, Error> {
    SYSTEM.vap_pres_from_t_dew_point(t_dew_point)
}

/// Vapour pressure deficit: saturation pressure minus actual vapour pressure.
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
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if an input is outside the range given above;
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip;
///
/// let vapor_pressure_deficit = ip::vapor_pressure_deficit(-76.0, 1e-05, 8.7)?;
/// assert!((vapor_pressure_deficit - (1.7001771403484e-05_f64)).abs() <= 1e-9 * (1.7001771403484e-05_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetVaporPressureDeficit` and its docstring
///   (read: direct)
/// * Oke (1987), as named in the `PsychroLib` docstring of `GetVaporPressureDeficit` (title not given
///   there), eqn 2.13a (read: via; as cited by `PsychroLib` in the docstring of
///   `GetVaporPressureDeficit`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn vapor_pressure_deficit(
    t_dry_bulb: f64,
    hum_ratio: f64,
    pressure: f64,
) -> Result<f64, Error> {
    SYSTEM.vapor_pressure_deficit(t_dry_bulb, hum_ratio, pressure)
}
