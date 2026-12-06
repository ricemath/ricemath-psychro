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
    crate::system::System::hum_ratio_from_specific_hum(specific_hum)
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
    crate::system::System::hum_ratio_from_vap_pres(vap_pres, pressure)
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
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, eqn 9b (read: via; as cited by `PsychroLib` in
///   the docstring of `GetSpecificHumFromHumRatio`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn specific_hum_from_hum_ratio(hum_ratio: f64) -> Result<f64, Error> {
    crate::system::System::specific_hum_from_hum_ratio(hum_ratio)
}

/// Pressure of the standard atmosphere at an altitude.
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
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, eqn 20 solved for pw (read: via; as cited by
///   `PsychroLib` in the docstring of `GetVapPresFromHumRatio`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn vap_pres_from_hum_ratio(hum_ratio: f64, pressure: f64) -> Result<f64, Error> {
    crate::system::System::vap_pres_from_hum_ratio(hum_ratio, pressure)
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
