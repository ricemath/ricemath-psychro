//! The SI functions: degC, Pa, kg, m, J.
//!
//! Temperatures are in degrees Celsius (degC), pressures in pascals (Pa), humidity ratios in
//! kg of water per kg of dry air, enthalpies in J/kg of dry air, volumes in m3/kg of dry air,
//! densities in kg/m3 and altitudes in metres.
//!
//! Every function returns `Result<f64, Error>` (the `calc_from_*` functions return
//! `Result<MoistAir, Error>`). The same names exist in the sibling module; the two modules differ
//! only in units and in the rounded constants of each unit system.

use crate::error::Error;
use crate::system::{MoistAir, SI as SYSTEM};

/// All main properties from dry-bulb temperature, relative humidity and pressure.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// The root is found by bisection to a bracket of 1e-14 (degC), which meets the solver tolerance of
/// 1e-09 K of the specification.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. Valid from -100 to 200.
/// * `rel_hum`: Relative humidity, fraction, in 1. Valid from 0 to 1.
/// * `pressure`: Total (atmospheric) pressure, in Pa. The source states no range. Tested from
///   1000 to 1000000. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// A [`MoistAir`] state with the fields `hum_ratio` (kg/kg), `t_wet_bulb` (degC),
/// `t_dew_point` (degC), `vap_pres` (Pa), `moist_air_enthalpy` (J/kg), `moist_air_volume` (m3/kg),
/// `degree_of_saturation` (1). The field `rel_hum` holds the input value.
///
/// # Usage
///
/// Use it when you know the relative humidity and want the whole state; for one property, call the
/// single function, which does less work. With a measured dew point or wet bulb, use the sibling
/// `calc_from_*` function. Inputs: degC (-100 to 200), a fraction (0 to 1), Pa (tested 1000 to
/// 1000000). Common mistakes: 50 for 50 % (pass 0.5), or kPa for Pa. [`crate::si32`] takes `f32`,
/// computes in f64 and rounds each result once; keep f64 if you need more than `f32` digits.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if `rel_hum` is outside 0 to 1, `t_dry_bulb` is outside -100 to 200,
///   `pressure` is zero or below, or the dew point of the state would be below -100 (this names
///   `rel_hum`);
/// * `inconsistent_inputs` if the vapour pressure is not below `pressure`;
/// * `no_convergence` if the solver ends without meeting its tolerance (it always ends: the
///   iteration is capped).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{calc_from_rel_hum, hum_ratio_from_rel_hum};
///
/// let state = calc_from_rel_hum(25.0, 0.5, 101_325.0)?;
/// assert_eq!(state.hum_ratio, hum_ratio_from_rel_hum(25.0, 0.5, 101_325.0)?);
/// assert!(state.t_dew_point < state.t_wet_bulb && state.t_wet_bulb < 25.0);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// A cold, dry state:
///
/// ```
/// use ricemath_psychro::si;
///
/// let state = si::calc_from_rel_hum(-60.0, 0.05, 60000.0)?;
/// assert!((state.degree_of_saturation - (0.049999143674638_f64)).abs() <= 1e-9 * (0.049999143674638_f64).abs());
/// assert!((state.hum_ratio - (5.606181866014698e-07_f64)).abs() <= 1e-9 * (5.606181866014698e-07_f64).abs());
/// assert!((state.moist_air_enthalpy - (-60358.66045890493_f64)).abs() <= 1e-9 * (-60358.66045890493_f64).abs());
/// assert!((state.moist_air_volume - (1.0197176241669645_f64)).abs() <= 1e-9 * (1.0197176241669645_f64).abs());
/// assert!((state.t_dew_point - (-80.07819167619856_f64)).abs() <= 1e-9 * (-80.07819167619856_f64).abs());
/// assert!((state.t_wet_bulb - (-60.02998934694205_f64)).abs() <= 1e-9 * (-60.02998934694205_f64).abs());
/// assert!((state.vap_pres - (0.05408365832317284_f64)).abs() <= 1e-9 * (0.05408365832317284_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// * [`calc_from_t_dew_point`]: the same state from a dew point.
/// * [`calc_from_t_wet_bulb`]: the same state from a wet bulb.
/// * [`hum_ratio_from_rel_hum`]: only the humidity ratio.
/// * [`crate::si32::calc_from_rel_hum`]: the `f32` sibling.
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
/// The root is found by bisection to a bracket of 1e-14 (degC), which meets the solver tolerance of
/// 1e-09 K of the specification.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. Valid from -100 to 200.
/// * `t_dew_point`: Dew-point temperature, in degC. Valid from -100 to 200.
/// * `pressure`: Total (atmospheric) pressure, in Pa. The source states no range. Tested from
///   1000 to 1000000. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// A [`MoistAir`] state with the fields `hum_ratio` (kg/kg), `t_wet_bulb` (degC),
/// `rel_hum` (1), `vap_pres` (Pa), `moist_air_enthalpy` (J/kg), `moist_air_volume` (m3/kg),
/// `degree_of_saturation` (1). The field `t_dew_point` holds the input value.
///
/// # Usage
///
/// Use it when a dew point is measured (for example by a chilled mirror) and you want the whole
/// state. With a relative humidity or wet bulb, use the sibling `calc_from_*` function.
/// Inputs: degC (both -100 to 200), Pa (tested 1000 to 1000000).
/// Common mistakes: swapping the two temperatures (the dew point is never above the dry bulb), or
/// kPa for Pa. [`crate::si32`] takes `f32`, computes in f64 and rounds each result once; keep f64
/// if you need more than `f32` digits.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if a temperature is outside -100 to 200, `pressure` is zero or below, or the
///   floored humidity ratio gives a dew point below -100 (very low pressure and moisture);
/// * `inconsistent_inputs` if `t_dew_point` is above `t_dry_bulb`, or the saturation pressure at
///   the dew point is not below `pressure`;
/// * `no_convergence` if the solver ends without meeting its tolerance (it always ends: the
///   iteration is capped).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{calc_from_t_dew_point, hum_ratio_from_t_dew_point};
///
/// let state = calc_from_t_dew_point(25.0, 15.0, 101_325.0)?;
/// assert_eq!(state.hum_ratio, hum_ratio_from_t_dew_point(15.0, 101_325.0)?);
/// assert_eq!(state.t_dew_point, 15.0);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// A cold, dry state:
///
/// ```
/// use ricemath_psychro::si;
///
/// let state = si::calc_from_t_dew_point(-60.0, -70.0, 60000.0)?;
/// assert!((state.degree_of_saturation - (0.24202453337641933_f64)).abs() <= 1e-9 * (0.24202453337641933_f64).abs());
/// assert!((state.hum_ratio - (2.713713576726321e-06_f64)).abs() <= 1e-9 * (2.713713576726321e-06_f64).abs());
/// assert!((state.moist_air_enthalpy - (-60353.51585277977_f64)).abs() <= 1e-9 * (-60353.51585277977_f64).abs());
/// assert!((state.moist_air_volume - (1.0197211542953142_f64)).abs() <= 1e-9 * (1.0197211542953142_f64).abs());
/// assert!((state.rel_hum - (0.24202784061313593_f64)).abs() <= 1e-9 * (0.24202784061313593_f64).abs());
/// assert!((state.t_wet_bulb - (-60.023927400098515_f64)).abs() <= 1e-9 * (-60.023927400098515_f64).abs());
/// assert!((state.vap_pres - (0.26179502072832356_f64)).abs() <= 1e-9 * (0.26179502072832356_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// * [`calc_from_rel_hum`]: the same state from a relative humidity.
/// * [`calc_from_t_wet_bulb`]: the same state from a wet bulb.
/// * [`hum_ratio_from_t_dew_point`]: only the humidity ratio.
/// * [`crate::si32::calc_from_t_dew_point`]: the `f32` sibling.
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
/// The root is found by bisection to a bracket of 1e-14 (degC), which meets the solver tolerance of
/// 1e-09 K of the specification.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. The source states no range. Tested from -100 to
///   200.
/// * `t_wet_bulb`: Wet-bulb temperature, in degC. Valid from -100 to 200.
/// * `pressure`: Total (atmospheric) pressure, in Pa. The source states no range. Tested from
///   1000 to 1000000. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// A [`MoistAir`] state with the fields `hum_ratio` (kg/kg), `t_dew_point` (degC),
/// `rel_hum` (1), `vap_pres` (Pa), `moist_air_enthalpy` (J/kg), `moist_air_volume` (m3/kg),
/// `degree_of_saturation` (1). The field `t_wet_bulb` holds the input value.
///
/// # Usage
///
/// Use it with psychrometer readings (dry bulb and wet bulb) when you want the whole state. With a
/// relative humidity or dew point, use the sibling `calc_from_*` function.
/// Inputs: degC (wet bulb -100 to 200; dry bulb tested over the same span), Pa (tested 1000 to
/// 1000000). Common mistakes: swapping the temperatures, or a wet bulb so far below the dry bulb
/// that the humidity ratio is silently floored at 1e-7. [`crate::si32`] takes `f32`, computes in
/// f64 and rounds each result once; keep f64 if you need more than `f32` digits.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if a temperature is outside -100 to 200, `pressure` is zero or below, or the
///   dew point of the state would be below -100;
/// * `inconsistent_inputs` if `t_wet_bulb` is above `t_dry_bulb`, or a saturation or vapour
///   pressure is not below `pressure`;
/// * `no_convergence` if the solver ends without meeting its tolerance (it always ends: the
///   iteration is capped).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{calc_from_t_wet_bulb, hum_ratio_from_t_wet_bulb};
///
/// let state = calc_from_t_wet_bulb(25.0, 18.0, 101_325.0)?;
/// assert_eq!(state.hum_ratio, hum_ratio_from_t_wet_bulb(25.0, 18.0, 101_325.0)?);
/// assert_eq!(state.t_wet_bulb, 18.0);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// A cold state with the humidity ratio at its floor:
///
/// ```
/// use ricemath_psychro::si;
///
/// let state = si::calc_from_t_wet_bulb(-60.0, -65.0, 60000.0)?;
/// assert!((state.degree_of_saturation - (0.008918573258876671_f64)).abs() <= 1e-9 * (0.008918573258876671_f64).abs());
/// assert!((state.hum_ratio - (1e-07_f64)).abs() <= 1e-9 * (1e-07_f64).abs());
/// assert!((state.moist_air_enthalpy - (-60359.76106_f64)).abs() <= 1e-9 * (-60359.76106_f64).abs());
/// assert!((state.moist_air_volume - (1.0197168689559661_f64)).abs() <= 1e-9 * (1.0197168689559661_f64).abs());
/// assert!((state.rel_hum - (0.008918732610791614_f64)).abs() <= 1e-9 * (0.008918732610791614_f64).abs());
/// assert!((state.t_dew_point - (-90.02074356334025_f64)).abs() <= 1e-9 * (-90.02074356334025_f64).abs());
/// assert!((state.vap_pres - (0.009647153743955857_f64)).abs() <= 1e-9 * (0.009647153743955857_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// * [`calc_from_rel_hum`]: the same state from a relative humidity.
/// * [`calc_from_t_dew_point`]: the same state from a dew point.
/// * [`hum_ratio_from_t_wet_bulb`]: only the humidity ratio.
/// * [`crate::si32::calc_from_t_wet_bulb`]: the `f32` sibling.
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
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. Valid from -100 to 200.
/// * `hum_ratio`: Humidity ratio, mass of water per mass of dry air, in kg/kg. Valid from 0
///   upward.
/// * `pressure`: Total (atmospheric) pressure, in Pa. The source states no range. Tested from
///   1000 to 1000000. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Degree of saturation, humidity ratio over saturated humidity ratio, in 1.
///
/// # Usage
///
/// Use it for the ratio of humidity ratios. It is not the relative humidity (a ratio of vapour
/// pressures): for that, use [`rel_hum_from_hum_ratio`].
/// Inputs: degC (-100 to 200), kg/kg (0 upward), Pa (tested 1000 to 1000000).
/// Common mistakes: g/kg for kg/kg, or reading the result as a percentage.
/// [`crate::si32`] takes `f32`, computes in f64 and rounds the result once.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if `t_dry_bulb` is outside -100 to 200, `hum_ratio` is negative, `pressure`
///   is zero or below, or the result overflows;
/// * `inconsistent_inputs` if the saturation pressure at `t_dry_bulb` is not below `pressure`.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{degree_of_saturation, sat_hum_ratio};
///
/// let mu = degree_of_saturation(25.0, 0.01, 101_325.0)?;
/// assert_eq!(mu, 0.01 / sat_hum_ratio(25.0, 101_325.0)?);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// A cold state:
///
/// ```
/// use ricemath_psychro::si;
///
/// let degree_of_saturation = si::degree_of_saturation(-60.0, 1e-05, 60000.0)?;
/// assert!((degree_of_saturation - (0.8918573258876672_f64)).abs() <= 1e-9 * (0.8918573258876672_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// * [`rel_hum_from_hum_ratio`]: the ratio of vapour pressures instead.
/// * [`sat_hum_ratio`]: the denominator of this ratio.
/// * [`crate::si32::degree_of_saturation`]: the `f32` sibling.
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
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. The source states no range. Tested from -100 to
///   200.
/// * `pressure`: Total (atmospheric) pressure, in Pa. The source states no range. Tested from
///   1000 to 1000000. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Density of dry air, in kg/m3.
///
/// # Usage
///
/// Use it for air with no water vapour; for humid air use [`moist_air_density`].
/// Inputs: degC (tested -100 to 200), Pa (tested 1000 to 1000000).
/// Common mistakes: kPa for Pa, or kelvin for degC; neither is reported as an error.
/// For arrays use [`crate::batch::dry_air_density`]. [`crate::si32`] takes `f32`, computes in f64
/// and rounds the result once.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if `pressure` is zero or below, `t_dry_bulb` is at or below -273.15, or the
///   result overflows.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{dry_air_density, dry_air_volume};
///
/// let density = dry_air_density(25.0, 101_325.0)?;
/// assert!((density * dry_air_volume(25.0, 101_325.0)? - 1.0).abs() < 1e-12);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// A cold state:
///
/// ```
/// use ricemath_psychro::si;
///
/// let dry_air_density = si::dry_air_density(-60.0, 60000.0)?;
/// assert!((dry_air_density - (0.9806645268207115_f64)).abs() <= 1e-9 * (0.9806645268207115_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// * [`dry_air_volume`]: the inverse quantity, volume per mass.
/// * [`moist_air_density`]: the same quantity for humid air.
/// * [`crate::batch::dry_air_density`]: the batch form.
/// * [`crate::si32::dry_air_density`]: the `f32` sibling.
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
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. The source states no range. Tested from -100 to
///   200.
///
/// # Returns
///
/// Enthalpy of dry air, in J/kg.
///
/// # Usage
///
/// Use it for the dry-air part of an enthalpy; for humid air use [`moist_air_enthalpy`].
/// Input: degC (tested -100 to 200; no range is checked). The result is in J/kg, zero at 0 degC.
/// Common mistakes: reading the result as kJ/kg, or passing kelvin.
/// [`crate::si32`] takes `f32`, computes in f64 and rounds the result once.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if `t_dry_bulb` is NaN or infinite;
/// * `out_of_range` if the result overflows.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::dry_air_enthalpy;
///
/// // 1006 J/(kg K) times 25 K above 0 degC.
/// let enthalpy = dry_air_enthalpy(25.0)?;
/// assert!((enthalpy - 1006.0 * 25.0).abs() < 1e-8);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// A cold state:
///
/// ```
/// use ricemath_psychro::si;
///
/// let dry_air_enthalpy = si::dry_air_enthalpy(-60.0)?;
/// assert!((dry_air_enthalpy - (-60360.0_f64)).abs() <= 1e-9 * (-60360.0_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// * [`moist_air_enthalpy`]: includes the water vapour.
/// * [`sat_air_enthalpy`]: enthalpy of saturated air.
/// * [`crate::si32::dry_air_enthalpy`]: the `f32` sibling.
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
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. The source states no range. Tested from -100 to
///   200.
/// * `pressure`: Total (atmospheric) pressure, in Pa. The source states no range. Tested from
///   1000 to 1000000. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Specific volume of dry air, in m3/kg.
///
/// # Usage
///
/// Use it for air with no water vapour; for humid air use [`moist_air_volume`].
/// Inputs: degC (tested -100 to 200), Pa (tested 1000 to 1000000).
/// Common mistakes: kPa for Pa, or kelvin for degC; neither is reported as an error.
/// [`crate::si32`] takes `f32`, computes in f64 and rounds the result once.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if `pressure` is zero or below, `t_dry_bulb` is at or below -273.15, or the
///   result overflows.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{dry_air_density, dry_air_volume};
///
/// let volume = dry_air_volume(25.0, 101_325.0)?;
/// assert!((volume * dry_air_density(25.0, 101_325.0)? - 1.0).abs() < 1e-12);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// A cold state:
///
/// ```
/// use ricemath_psychro::si;
///
/// let dry_air_volume = si::dry_air_volume(-60.0, 60000.0)?;
/// assert!((dry_air_volume - (1.019716705_f64)).abs() <= 1e-9 * (1.019716705_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// * [`dry_air_density`]: the inverse quantity, mass per volume.
/// * [`moist_air_volume`]: the same quantity for humid air.
/// * [`crate::si32::dry_air_volume`]: the `f32` sibling.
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
/// * `enthalpy`: Enthalpy of moist air per mass of dry air, in J/kg. The source states no range.
///   Tested from -60000 to 2400000.
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. The source states no range. Tested from -100 to
///   200.
///
/// # Returns
///
/// Humidity ratio, mass of water per mass of dry air, in kg/kg.
///
/// # Usage
///
/// Use it when the enthalpy and dry bulb are known; to find the temperature instead, use
/// [`t_dry_bulb_from_enthalpy_and_hum_ratio`].
/// Inputs: J/kg of dry air (tested -60000 to 2400000), degC (tested -100 to 200).
/// Common mistakes: kJ/kg for J/kg, or an enthalpy below that of dry air, which is not an error:
/// the result is floored at 1e-7. [`crate::si32`] takes `f32`, computes in f64 and rounds once.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if `t_dry_bulb` is so low (below about -1344) that the latent term is not
///   positive, or the result overflows (names `enthalpy`).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{hum_ratio_from_enthalpy_and_t_dry_bulb, moist_air_enthalpy};
///
/// let enthalpy = moist_air_enthalpy(25.0, 0.01)?;
/// let hum_ratio = hum_ratio_from_enthalpy_and_t_dry_bulb(enthalpy, 25.0)?;
/// assert!((hum_ratio - 0.01).abs() < 1e-12);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// A cold state:
///
/// ```
/// use ricemath_psychro::si;
///
/// let hum_ratio = si::hum_ratio_from_enthalpy_and_t_dry_bulb(-20000.0, -60.0)?;
/// assert!((hum_ratio - (0.01689126977483887_f64)).abs() <= 1e-9 * (0.01689126977483887_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// * [`moist_air_enthalpy`]: the inverse in the humidity ratio.
/// * [`t_dry_bulb_from_enthalpy_and_hum_ratio`]: solves the same equation for temperature.
/// * [`crate::si32::hum_ratio_from_enthalpy_and_t_dry_bulb`]: the `f32` sibling.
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
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. Valid from -100 to 200.
/// * `rel_hum`: Relative humidity, fraction, in 1. Valid from 0 to 1.
/// * `pressure`: Total (atmospheric) pressure, in Pa. The source states no range. Tested from
///   1000 to 1000000. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Humidity ratio, mass of water per mass of dry air, in kg/kg.
///
/// # Usage
///
/// Use it when the relative humidity is known; for the whole state use [`calc_from_rel_hum`].
/// With a dew point or wet bulb, use the matching `hum_ratio_from_*` function.
/// Inputs: degC (-100 to 200), a fraction (0 to 1), Pa (tested 1000 to 1000000).
/// Common mistakes: 50 for 50 % (pass 0.5), or kPa for Pa. A dry state gives 1e-7, not zero.
/// [`crate::si32`] takes `f32`, computes in f64 and rounds the result once.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if `rel_hum` is outside 0 to 1, `pressure` is zero or below, or
///   `t_dry_bulb` is outside -100 to 200;
/// * `inconsistent_inputs` if the vapour pressure is not below `pressure`.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{
///     hum_ratio_from_rel_hum, hum_ratio_from_vap_pres, vap_pres_from_rel_hum,
/// };
///
/// let hum_ratio = hum_ratio_from_rel_hum(25.0, 0.5, 101_325.0)?;
/// let vap_pres = vap_pres_from_rel_hum(25.0, 0.5)?;
/// assert_eq!(hum_ratio, hum_ratio_from_vap_pres(vap_pres, 101_325.0)?);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// A cold state:
///
/// ```
/// use ricemath_psychro::si;
///
/// let hum_ratio = si::hum_ratio_from_rel_hum(-60.0, 0.05, 60000.0)?;
/// assert!((hum_ratio - (5.606181866014698e-07_f64)).abs() <= 1e-9 * (5.606181866014698e-07_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// * [`rel_hum_from_hum_ratio`]: the inverse.
/// * [`hum_ratio_from_t_dew_point`]: the same quantity from a dew point.
/// * [`hum_ratio_from_t_wet_bulb`]: the same quantity from a wet bulb.
/// * [`crate::si32::hum_ratio_from_rel_hum`]: the `f32` sibling.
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
/// * `specific_hum`: Specific humidity, mass of water per mass of moist air, in kg/kg. Valid from
///   0 to 1 (the upper limit is excluded).
///
/// # Returns
///
/// Humidity ratio, mass of water per mass of dry air, in kg/kg.
///
/// # Usage
///
/// Use it to convert data given per mass of moist air (specific humidity) into the per mass of dry
/// air basis that the other functions take.
/// Input: kg/kg, from 0 up to but not including 1.
/// Common mistakes: g/kg for kg/kg, or passing a humidity ratio, which is a different basis.
/// Results below 1e-7 are raised to 1e-7. [`crate::si32`] takes `f32` and rounds once from f64.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if `specific_hum` is NaN or infinite;
/// * `out_of_range` if `specific_hum` is below 0, or is 1 or above.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{hum_ratio_from_specific_hum, specific_hum_from_hum_ratio};
///
/// let specific_hum = specific_hum_from_hum_ratio(0.01)?;
/// assert!((hum_ratio_from_specific_hum(specific_hum)? - 0.01).abs() < 1e-12);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// A very dry state:
///
/// ```
/// use ricemath_psychro::si;
///
/// let hum_ratio = si::hum_ratio_from_specific_hum(0.0001)?;
/// assert!((hum_ratio - (0.00010001000100010001_f64)).abs() <= 1e-9 * (0.00010001000100010001_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// * [`specific_hum_from_hum_ratio`]: the inverse.
/// * [`hum_ratio_from_vap_pres`]: the same quantity from a vapour pressure.
/// * [`crate::si32::hum_ratio_from_specific_hum`]: the `f32` sibling.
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
/// * `t_dew_point`: Dew-point temperature, in degC. Valid from -100 to 200.
/// * `pressure`: Total (atmospheric) pressure, in Pa. The source states no range. Tested from
///   1000 to 1000000. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Humidity ratio, mass of water per mass of dry air, in kg/kg.
///
/// # Usage
///
/// Use it when a dew point is known; for the whole state use [`calc_from_t_dew_point`].
/// Inputs: degC (-100 to 200), Pa (tested 1000 to 1000000).
/// Common mistakes: passing the dry-bulb temperature as the dew point (that gives saturated air),
/// or kPa for Pa. The dry bulb is not an input, so it is not checked against the dew point.
/// [`crate::si32`] takes `f32`, computes in f64 and rounds the result once.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if `t_dew_point` is outside -100 to 200 or `pressure` is zero or below;
/// * `inconsistent_inputs` if the saturation pressure at the dew point is not below `pressure`.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{
///     hum_ratio_from_t_dew_point, hum_ratio_from_vap_pres, vap_pres_from_t_dew_point,
/// };
///
/// let hum_ratio = hum_ratio_from_t_dew_point(15.0, 101_325.0)?;
/// let vap_pres = vap_pres_from_t_dew_point(15.0)?;
/// assert_eq!(hum_ratio, hum_ratio_from_vap_pres(vap_pres, 101_325.0)?);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// A cold state:
///
/// ```
/// use ricemath_psychro::si;
///
/// let hum_ratio = si::hum_ratio_from_t_dew_point(-70.0, 60000.0)?;
/// assert!((hum_ratio - (2.713713576726321e-06_f64)).abs() <= 1e-9 * (2.713713576726321e-06_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// * [`t_dew_point_from_hum_ratio`]: the inverse.
/// * [`hum_ratio_from_rel_hum`]: the same quantity from a relative humidity.
/// * [`hum_ratio_from_t_wet_bulb`]: the same quantity from a wet bulb.
/// * [`crate::si32::hum_ratio_from_t_dew_point`]: the `f32` sibling.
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
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. The source states no range. Tested from -100 to
///   200.
/// * `t_wet_bulb`: Wet-bulb temperature, in degC. Valid from -100 to 200.
/// * `pressure`: Total (atmospheric) pressure, in Pa. The source states no range. Tested from
///   1000 to 1000000. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Humidity ratio, mass of water per mass of dry air, in kg/kg.
///
/// # Usage
///
/// Use it with psychrometer readings; for the whole state use [`calc_from_t_wet_bulb`].
/// Inputs: degC (wet bulb -100 to 200; dry bulb tested over the same span), Pa (tested 1000 to
/// 1000000). Common mistakes: swapping the temperatures, or kPa for Pa. A wet bulb far below the
/// dry bulb is not an error: the result is floored at 1e-7. The equations change at 0 degC wet
/// bulb. [`crate::si32`] takes `f32`, computes in f64 and rounds the result once.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if `t_wet_bulb` is outside -100 to 200, `pressure` is zero or below, or an
///   extreme `t_dry_bulb` makes the equation undefined or overflow;
/// * `inconsistent_inputs` if `t_wet_bulb` is above `t_dry_bulb`, or the saturation pressure at
///   the wet bulb is not below `pressure`.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{hum_ratio_from_t_wet_bulb, t_wet_bulb_from_hum_ratio};
///
/// let hum_ratio = hum_ratio_from_t_wet_bulb(25.0, 18.0, 101_325.0)?;
/// let wet_bulb = t_wet_bulb_from_hum_ratio(25.0, hum_ratio, 101_325.0)?;
/// assert!((wet_bulb - 18.0).abs() < 1e-9);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// A cold state at the floor:
///
/// ```
/// use ricemath_psychro::si;
///
/// let hum_ratio = si::hum_ratio_from_t_wet_bulb(-60.0, -65.0, 60000.0)?;
/// assert!((hum_ratio - (1e-07_f64)).abs() <= 1e-9 * (1e-07_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// * [`t_wet_bulb_from_hum_ratio`]: the inverse (a solver).
/// * [`hum_ratio_from_t_dew_point`]: the same quantity from a dew point.
/// * [`hum_ratio_from_rel_hum`]: the same quantity from a relative humidity.
/// * [`crate::si32::hum_ratio_from_t_wet_bulb`]: the `f32` sibling.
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
/// * `vap_pres`: Partial pressure of water vapour in moist air, in Pa. Valid from 0 upward.
/// * `pressure`: Total (atmospheric) pressure, in Pa. The source states no range. Tested from
///   1000 to 1000000. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Humidity ratio, mass of water per mass of dry air, in kg/kg.
///
/// # Usage
///
/// Use it when the partial pressure of vapour is known; from a relative humidity or dew point,
/// use the matching `hum_ratio_from_*` function.
/// Inputs: Pa (0 upward), Pa (total pressure, tested 1000 to 1000000).
/// Common mistakes: swapping the two pressures, or hPa or kPa for Pa. Results below 1e-7 are
/// raised to 1e-7. For arrays use [`crate::batch::hum_ratio_from_vap_pres`].
/// [`crate::si32`] takes `f32`, computes in f64 and rounds the result once.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if `vap_pres` is negative, `pressure` is zero or below, or the result
///   overflows;
/// * `inconsistent_inputs` if `vap_pres` is not below `pressure`.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{hum_ratio_from_vap_pres, vap_pres_from_hum_ratio};
///
/// let hum_ratio = hum_ratio_from_vap_pres(1500.0, 101_325.0)?;
/// let vap_pres = vap_pres_from_hum_ratio(hum_ratio, 101_325.0)?;
/// assert!((vap_pres - 1500.0).abs() < 1e-8);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// A very dry state:
///
/// ```
/// use ricemath_psychro::si;
///
/// let hum_ratio = si::hum_ratio_from_vap_pres(5.0, 60000.0)?;
/// assert!((hum_ratio - (5.1833069422451874e-05_f64)).abs() <= 1e-9 * (5.1833069422451874e-05_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// * [`vap_pres_from_hum_ratio`]: the inverse.
/// * [`hum_ratio_from_rel_hum`]: the same quantity from a relative humidity.
/// * [`crate::batch::hum_ratio_from_vap_pres`]: the batch form.
/// * [`crate::si32::hum_ratio_from_vap_pres`]: the `f32` sibling.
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
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. The source states no range. Tested from -100 to
///   200.
/// * `hum_ratio`: Humidity ratio, mass of water per mass of dry air, in kg/kg. Valid from 0
///   upward.
/// * `pressure`: Total (atmospheric) pressure, in Pa. The source states no range. Tested from
///   1000 to 1000000. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Density of moist air (mass of dry air plus water per volume), in kg/m3.
///
/// # Usage
///
/// Use it for the mass of humid air per volume (dry air plus water); for dry air use
/// [`dry_air_density`]. It is not one over [`moist_air_volume`], which is per mass of dry air.
/// Inputs: degC (tested -100 to 200), kg/kg (0 upward), Pa (tested 1000 to 1000000).
/// Common mistakes: g/kg for kg/kg, or kPa for Pa.
/// For arrays use [`crate::batch::moist_air_density`]. [`crate::si32`] takes `f32`, computes in
/// f64 and rounds the result once.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if `hum_ratio` is negative, `pressure` is zero or below, `t_dry_bulb` is at
///   or below -273.15, or the result overflows.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{moist_air_density, moist_air_volume};
///
/// let density = moist_air_density(25.0, 0.01, 101_325.0)?;
/// let volume = moist_air_volume(25.0, 0.01, 101_325.0)?;
/// assert!((density - (1.0 + 0.01) / volume).abs() < 1e-12);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// A cold state:
///
/// ```
/// use ricemath_psychro::si;
///
/// let moist_air_density = si::moist_air_density(-60.0, 1e-05, 60000.0)?;
/// assert!((moist_air_density - (0.9806585658687756_f64)).abs() <= 1e-9 * (0.9806585658687756_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// * [`moist_air_volume`]: volume per mass of dry air.
/// * [`dry_air_density`]: the same quantity without water.
/// * [`crate::batch::moist_air_density`]: the batch form.
/// * [`crate::si32::moist_air_density`]: the `f32` sibling.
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
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. The source states no range. Tested from -100 to
///   200.
/// * `hum_ratio`: Humidity ratio, mass of water per mass of dry air, in kg/kg. Valid from 0
///   upward.
///
/// # Returns
///
/// Enthalpy of moist air per mass of dry air, in J/kg.
///
/// # Usage
///
/// Use it for the enthalpy of humid air, per kg of dry air; for dry air use [`dry_air_enthalpy`],
/// for saturated air [`sat_air_enthalpy`]. Inputs: degC (tested -100 to 200), kg/kg (0 upward).
/// Common mistakes: reading J/kg as kJ/kg, or g/kg for kg/kg.
/// For arrays use [`crate::batch::moist_air_enthalpy`]. [`crate::si32`] takes `f32`, computes in
/// f64 and rounds the result once.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if `hum_ratio` is negative or the result overflows.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{moist_air_enthalpy, t_dry_bulb_from_enthalpy_and_hum_ratio};
///
/// let enthalpy = moist_air_enthalpy(25.0, 0.01)?;
/// let t_dry_bulb = t_dry_bulb_from_enthalpy_and_hum_ratio(enthalpy, 0.01)?;
/// assert!((t_dry_bulb - 25.0).abs() < 1e-9);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// A cold state:
///
/// ```
/// use ricemath_psychro::si;
///
/// let moist_air_enthalpy = si::moist_air_enthalpy(-60.0, 1e-05)?;
/// assert!((moist_air_enthalpy - (-60336.106_f64)).abs() <= 1e-9 * (-60336.106_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// * [`t_dry_bulb_from_enthalpy_and_hum_ratio`]: the inverse in temperature.
/// * [`hum_ratio_from_enthalpy_and_t_dry_bulb`]: the inverse in humidity ratio.
/// * [`crate::batch::moist_air_enthalpy`]: the batch form.
/// * [`crate::si32::moist_air_enthalpy`]: the `f32` sibling.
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
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. The source states no range. Tested from -100 to
///   200.
/// * `hum_ratio`: Humidity ratio, mass of water per mass of dry air, in kg/kg. Valid from 0
///   upward.
/// * `pressure`: Total (atmospheric) pressure, in Pa. The source states no range. Tested from
///   1000 to 1000000. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Specific volume of moist air per mass of dry air, in m3/kg.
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
/// use ricemath_psychro::si;
///
/// let moist_air_volume = si::moist_air_volume(-60.0, 1e-05, 60000.0)?;
/// assert!((moist_air_volume - (1.0197331005966186_f64)).abs() <= 1e-9 * (1.0197331005966186_f64).abs());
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
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. Valid from -100 to 200.
/// * `hum_ratio`: Humidity ratio, mass of water per mass of dry air, in kg/kg. Valid from 0
///   upward.
/// * `pressure`: Total (atmospheric) pressure, in Pa. The source states no range. Tested from
///   1000 to 1000000. A pressure of zero or below is out of range (an addition of this crate: the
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
/// use ricemath_psychro::si;
///
/// let rel_hum = si::rel_hum_from_hum_ratio(-60.0, 1e-05, 60000.0)?;
/// assert!((rel_hum - (0.8918590646416624_f64)).abs() <= 1e-9 * (0.8918590646416624_f64).abs());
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
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. Valid from -100 to 200.
/// * `t_dew_point`: Dew-point temperature, in degC. Valid from -100 to 200.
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
/// use ricemath_psychro::si;
///
/// let rel_hum = si::rel_hum_from_t_dew_point(-60.0, -70.0)?;
/// assert!((rel_hum - (0.24202784061313593_f64)).abs() <= 1e-9 * (0.24202784061313593_f64).abs());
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
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. Valid from -100 to 200.
/// * `t_wet_bulb`: Wet-bulb temperature, in degC. Valid from -100 to 200.
/// * `pressure`: Total (atmospheric) pressure, in Pa. The source states no range. Tested from
///   1000 to 1000000. A pressure of zero or below is out of range (an addition of this crate: the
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
/// use ricemath_psychro::si;
///
/// let rel_hum = si::rel_hum_from_t_wet_bulb(-60.0, -65.0, 60000.0)?;
/// assert!((rel_hum - (0.008918732610791614_f64)).abs() <= 1e-9 * (0.008918732610791614_f64).abs());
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
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. Valid from -100 to 200.
/// * `vap_pres`: Partial pressure of water vapour in moist air, in Pa. Valid from 0 upward.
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
/// use ricemath_psychro::si;
///
/// let rel_hum = si::rel_hum_from_vap_pres(-60.0, 5.0)?;
/// assert!((rel_hum - (4.622468371243376_f64)).abs() <= 1e-9 * (4.622468371243376_f64).abs());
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
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. Valid from -100 to 200.
/// * `pressure`: Total (atmospheric) pressure, in Pa. The source states no range. Tested from
///   1000 to 1000000. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Enthalpy of saturated air per mass of dry air, in J/kg.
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
/// use ricemath_psychro::si;
///
/// let sat_air_enthalpy = si::sat_air_enthalpy(-60.0, 60000.0)?;
/// assert!((sat_air_enthalpy - (-60333.20871925762_f64)).abs() <= 1e-9 * (-60333.20871925762_f64).abs());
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
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. Valid from -100 to 200.
/// * `pressure`: Total (atmospheric) pressure, in Pa. The source states no range. Tested from
///   1000 to 1000000. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Humidity ratio of saturated air, in kg/kg.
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
/// use ricemath_psychro::si;
///
/// let sat_hum_ratio = si::sat_hum_ratio(-60.0, 60000.0)?;
/// assert!((sat_hum_ratio - (1.1212555763946866e-05_f64)).abs() <= 1e-9 * (1.1212555763946866e-05_f64).abs());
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
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. Valid from -100 to 200.
///
/// # Returns
///
/// Saturation vapour pressure, in Pa.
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
/// use ricemath_psychro::si;
///
/// let sat_vap_pres = si::sat_vap_pres(-60.0)?;
/// assert!((sat_vap_pres - (1.0816731664634567_f64)).abs() <= 1e-9 * (1.0816731664634567_f64).abs());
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
/// * `station_pressure`: Observed pressure at the station altitude, in Pa. The source states no
///   range. Tested from 30000 to 110000.
/// * `altitude`: Altitude above sea level, in m. The source states no range. Tested from -500 to
///   10000.
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. The source states no range. Tested from -100 to
///   200.
///
/// # Returns
///
/// Pressure reduced to sea level, in Pa.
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
/// use ricemath_psychro::si;
///
/// let sea_level_pressure = si::sea_level_pressure(90000.0, -500.0, -60.0)?;
/// assert!((sea_level_pressure - (83017.61567193868_f64)).abs() <= 1e-9 * (83017.61567193868_f64).abs());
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
/// * `hum_ratio`: Humidity ratio, mass of water per mass of dry air, in kg/kg. Valid from 0
///   upward.
///
/// # Returns
///
/// Specific humidity, mass of water per mass of moist air, in kg/kg.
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
/// use ricemath_psychro::si;
///
/// let specific_hum = si::specific_hum_from_hum_ratio(1e-05)?;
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
/// * `altitude`: Altitude above sea level, in m. The source states no range. Tested from -500 to
///   10000.
///
/// # Returns
///
/// Pressure of the standard atmosphere at the altitude, in Pa.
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
/// use ricemath_psychro::si;
///
/// let standard_atm_pressure = si::standard_atm_pressure(-500.0)?;
/// assert!((standard_atm_pressure - (107477.53671243959_f64)).abs() <= 1e-9 * (107477.53671243959_f64).abs());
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
/// * `altitude`: Altitude above sea level, in m. The source states no range. Tested from -500 to
///   10000.
///
/// # Returns
///
/// Temperature of the standard atmosphere at the altitude, in degC.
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
/// use ricemath_psychro::si;
///
/// let standard_atm_temperature = si::standard_atm_temperature(-500.0)?;
/// assert!((standard_atm_temperature - (18.25_f64)).abs() <= 1e-9 * (18.25_f64).abs());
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
/// * `sea_level_pressure`: Pressure reduced to sea level, in Pa. The source states no range.
///   Tested from 30000 to 110000.
/// * `altitude`: Altitude above sea level, in m. The source states no range. Tested from -500 to
///   10000.
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. The source states no range. Tested from -100 to
///   200.
///
/// # Returns
///
/// Observed pressure at the station altitude, in Pa.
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
/// use ricemath_psychro::si;
///
/// let station_pressure = si::station_pressure(90000.0, -500.0, -60.0)?;
/// assert!((station_pressure - (97569.65355411831_f64)).abs() <= 1e-9 * (97569.65355411831_f64).abs());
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

/// Convert a temperature from kelvin to degrees Celsius.
///
/// # Arguments
///
/// * `t_kelvin`: Temperature in kelvin, in K. The source states no range. Tested from 173.15 to
///   473.15.
///
/// # Returns
///
/// Temperature in degrees Celsius, in degC.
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
/// use ricemath_psychro::si;
///
/// let t_celsius = si::t_celsius_from_t_kelvin(233.15)?;
/// assert!((t_celsius - (-39.99999999999999_f64)).abs() <= 1e-9 * (-39.99999999999999_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetTCelsiusFromTKelvin` and its docstring
///   (read: direct)
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, ch. 1 section 3 (read: via; as cited by
///   `PsychroLib` in the docstring of `GetTCelsiusFromTKelvin`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn t_celsius_from_t_kelvin(t_kelvin: f64) -> Result<f64, Error> {
    crate::system::shift("t_kelvin", t_kelvin, -273.15)
}

/// Dew-point temperature from dry-bulb temperature, humidity ratio and pressure.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// The root is found by bisection to a bracket of 1e-14 (degC), which meets the solver tolerance of
/// 1e-09 K of the specification.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. The source states no range. Tested from -100 to
///   200.
/// * `hum_ratio`: Humidity ratio, mass of water per mass of dry air, in kg/kg. Valid from 0
///   upward.
/// * `pressure`: Total (atmospheric) pressure, in Pa. The source states no range. Tested from
///   1000 to 1000000. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Dew-point temperature, in degC.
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
/// use ricemath_psychro::si;
///
/// let t_dew_point = si::t_dew_point_from_hum_ratio(-60.0, 1e-05, 60000.0)?;
/// assert!((t_dew_point - (-60.842769201151484_f64)).abs() <= 1e-9 * (-60.842769201151484_f64).abs());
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
/// The root is found by bisection to a bracket of 1e-14 (degC), which meets the solver tolerance of
/// 1e-09 K of the specification.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. Valid from -100 to 200.
/// * `rel_hum`: Relative humidity, fraction, in 1. Valid from 0 to 1.
///
/// # Returns
///
/// Dew-point temperature, in degC.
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
/// use ricemath_psychro::si;
///
/// let t_dew_point = si::t_dew_point_from_rel_hum(-60.0, 0.05)?;
/// assert!((t_dew_point - (-80.07819167619856_f64)).abs() <= 1e-9 * (-80.07819167619856_f64).abs());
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
/// The root is found by bisection to a bracket of 1e-14 (degC), which meets the solver tolerance of
/// 1e-09 K of the specification.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. The source states no range. Tested from -100 to
///   200.
/// * `t_wet_bulb`: Wet-bulb temperature, in degC. Valid from -100 to 200.
/// * `pressure`: Total (atmospheric) pressure, in Pa. The source states no range. Tested from
///   1000 to 1000000. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Dew-point temperature, in degC.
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
/// use ricemath_psychro::si;
///
/// let t_dew_point = si::t_dew_point_from_t_wet_bulb(-60.0, -65.0, 60000.0)?;
/// assert!((t_dew_point - (-90.02074356334025_f64)).abs() <= 1e-9 * (-90.02074356334025_f64).abs());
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
/// The root is found by bisection to a bracket of 1e-14 (degC), which meets the solver tolerance of
/// 1e-09 K of the specification.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. The source states no range. Tested from -100 to
///   200.
/// * `vap_pres`: Partial pressure of water vapour in moist air, in Pa. Valid from 0.0014051 to
///   1555074.
///
/// # Returns
///
/// Dew-point temperature, in degC.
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
/// use ricemath_psychro::si;
///
/// let t_dew_point = si::t_dew_point_from_vap_pres(-60.0, 5.0)?;
/// assert!((t_dew_point - (-60.0_f64)).abs() <= 1e-9 * (-60.0_f64).abs());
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
/// * `enthalpy`: Enthalpy of moist air per mass of dry air, in J/kg. The source states no range.
///   Tested from -60000 to 2400000.
/// * `hum_ratio`: Humidity ratio, mass of water per mass of dry air, in kg/kg. Valid from 0
///   upward.
///
/// # Returns
///
/// Dry-bulb temperature, in degC.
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
/// use ricemath_psychro::si;
///
/// let t_dry_bulb = si::t_dry_bulb_from_enthalpy_and_hum_ratio(-20000.0, 1e-05)?;
/// assert!((t_dry_bulb - (-19.90520851204938_f64)).abs() <= 1e-9 * (-19.90520851204938_f64).abs());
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
/// * `volume`: Specific volume of moist air per mass of dry air, in m3/kg. The source states no
///   range. Tested from 0.5 to 1.5.
/// * `hum_ratio`: Humidity ratio, mass of water per mass of dry air, in kg/kg. Valid from 0
///   upward.
/// * `pressure`: Total (atmospheric) pressure, in Pa. The source states no range. Tested from
///   1000 to 1000000. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Dry-bulb temperature, in degC.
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
/// use ricemath_psychro::si;
///
/// let t_dry_bulb = si::t_dry_bulb_from_moist_air_volume_and_hum_ratio(0.8, 1e-05, 60000.0)?;
/// assert!((t_dry_bulb - (-105.92977355032086_f64)).abs() <= 1e-9 * (-105.92977355032086_f64).abs());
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

/// Convert a temperature from degrees Celsius to kelvin.
///
/// # Arguments
///
/// * `t_celsius`: Temperature in degrees Celsius, in degC. The source states no range. Tested
///   from -100 to 200.
///
/// # Returns
///
/// Temperature in kelvin, in K.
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
/// use ricemath_psychro::si;
///
/// let t_kelvin = si::t_kelvin_from_t_celsius(-40.0)?;
/// assert!((t_kelvin - (233.15_f64)).abs() <= 1e-9 * (233.15_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetTKelvinFromTCelsius` and its docstring
///   (read: direct)
/// * ASHRAE Handbook - Fundamentals (2017), ch. 1, ch. 1 section 3 (read: via; as cited by
///   `PsychroLib` in the docstring of `GetTKelvinFromTCelsius`; the book was not read)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
pub fn t_kelvin_from_t_celsius(t_celsius: f64) -> Result<f64, Error> {
    crate::system::shift("t_celsius", t_celsius, 273.15)
}

/// Wet-bulb temperature from dry-bulb temperature, humidity ratio and pressure, by solving eqn 33 and 35.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// The root is found by bisection to a bracket of 1e-14 (degC), which meets the solver tolerance of
/// 1e-09 K of the specification.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. The source states no range. Tested from -100 to
///   200.
/// * `hum_ratio`: Humidity ratio, mass of water per mass of dry air, in kg/kg. Valid from 0
///   upward.
/// * `pressure`: Total (atmospheric) pressure, in Pa. The source states no range. Tested from
///   1000 to 1000000. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Wet-bulb temperature, in degC.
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
/// use ricemath_psychro::si;
///
/// let t_wet_bulb = si::t_wet_bulb_from_hum_ratio(-60.0, 1e-05, 60000.0)?;
/// assert!((t_wet_bulb - (-60.003413724740746_f64)).abs() <= 1e-9 * (-60.003413724740746_f64).abs());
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
/// The root is found by bisection to a bracket of 1e-14 (degC), which meets the solver tolerance of
/// 1e-09 K of the specification.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. Valid from -100 to 200.
/// * `rel_hum`: Relative humidity, fraction, in 1. Valid from 0 to 1.
/// * `pressure`: Total (atmospheric) pressure, in Pa. The source states no range. Tested from
///   1000 to 1000000. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Wet-bulb temperature, in degC.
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
/// use ricemath_psychro::si;
///
/// let t_wet_bulb = si::t_wet_bulb_from_rel_hum(-60.0, 0.05, 60000.0)?;
/// assert!((t_wet_bulb - (-60.02998934694205_f64)).abs() <= 1e-9 * (-60.02998934694205_f64).abs());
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
/// The root is found by bisection to a bracket of 1e-14 (degC), which meets the solver tolerance of
/// 1e-09 K of the specification.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. The source states no range. Tested from -100 to
///   200.
/// * `t_dew_point`: Dew-point temperature, in degC. Valid from -100 to 200.
/// * `pressure`: Total (atmospheric) pressure, in Pa. The source states no range. Tested from
///   1000 to 1000000. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Wet-bulb temperature, in degC.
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
/// use ricemath_psychro::si;
///
/// let t_wet_bulb = si::t_wet_bulb_from_t_dew_point(-60.0, -70.0, 60000.0)?;
/// assert!((t_wet_bulb - (-60.023927400098515_f64)).abs() <= 1e-9 * (-60.023927400098515_f64).abs());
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
/// * `hum_ratio`: Humidity ratio, mass of water per mass of dry air, in kg/kg. Valid from 0
///   upward.
/// * `pressure`: Total (atmospheric) pressure, in Pa. The source states no range. Tested from
///   1000 to 1000000. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Partial pressure of water vapour in moist air, in Pa.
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
/// use ricemath_psychro::si;
///
/// let vap_pres = si::vap_pres_from_hum_ratio(1e-05, 60000.0)?;
/// assert!((vap_pres - (0.9647000184900838_f64)).abs() <= 1e-9 * (0.9647000184900838_f64).abs());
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
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. Valid from -100 to 200.
/// * `rel_hum`: Relative humidity, fraction, in 1. Valid from 0 to 1.
///
/// # Returns
///
/// Partial pressure of water vapour in moist air, in Pa.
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
/// use ricemath_psychro::si;
///
/// let vap_pres = si::vap_pres_from_rel_hum(-60.0, 0.05)?;
/// assert!((vap_pres - (0.05408365832317284_f64)).abs() <= 1e-9 * (0.05408365832317284_f64).abs());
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
/// * `t_dew_point`: Dew-point temperature, in degC. Valid from -100 to 200.
///
/// # Returns
///
/// Partial pressure of water vapour in moist air, in Pa.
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
/// use ricemath_psychro::si;
///
/// let vap_pres = si::vap_pres_from_t_dew_point(-70.0)?;
/// assert!((vap_pres - (0.26179502072832356_f64)).abs() <= 1e-9 * (0.26179502072832356_f64).abs());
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
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. Valid from -100 to 200.
/// * `hum_ratio`: Humidity ratio, mass of water per mass of dry air, in kg/kg. Valid from 0
///   upward.
/// * `pressure`: Total (atmospheric) pressure, in Pa. The source states no range. Tested from
///   1000 to 1000000. A pressure of zero or below is out of range (an addition of this crate: the
///   source does not check it).
///
/// # Returns
///
/// Vapour pressure deficit, in Pa.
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
/// use ricemath_psychro::si;
///
/// let vapor_pressure_deficit = si::vapor_pressure_deficit(-60.0, 1e-05, 60000.0)?;
/// assert!((vapor_pressure_deficit - (0.11697314797337298_f64)).abs() <= 1e-9 * (0.11697314797337298_f64).abs());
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
