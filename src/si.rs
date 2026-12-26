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
/// Gives you the whole moist-air state in one call, when you know the temperature, the relative
/// humidity and the pressure. Use it when you need many properties at once.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// Calculated dew-point and wet-bulb temperatures meet a solver tolerance of 1e-9 K.
/// The calculation always terminates.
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
/// Calculated dew-point and wet-bulb temperatures meet a solver tolerance of 1e-9 K.
/// The calculation always terminates.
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
/// # How it fits
///
/// It calls [`hum_ratio_from_t_dew_point`] and then the same steps as [`calc_from_rel_hum`]. The
/// third entry point is [`calc_from_t_wet_bulb`].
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
/// Calculated dew-point and wet-bulb temperatures meet a solver tolerance of 1e-9 K.
/// The calculation always terminates.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. Valid from -100 to 200,
///   checked through the saturation-pressure calls in the solver chain.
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
/// Inputs: degC (wet bulb -100 to 200; dry bulb valid over the same span), Pa (tested 1000 to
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
/// # How it fits
///
/// It calls [`hum_ratio_from_t_wet_bulb`] and then the same steps as [`calc_from_rel_hum`]. The
/// other entry points are [`calc_from_t_dew_point`] and [`calc_from_rel_hum`].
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
/// # How it fits
///
/// It divides by [`sat_hum_ratio`]. Compare it with [`rel_hum_from_hum_ratio`], which uses
/// pressures. [`calc_from_rel_hum`] and its siblings return it in the `MoistAir` state. For the
/// idea behind the method, read about the [relative
/// humidity](https://en.wikipedia.org/wiki/Relative_humidity) (Wikipedia).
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
/// # How it fits
///
/// It is the inverse of [`dry_air_volume`]. For humid air use [`moist_air_density`]. For the idea
/// behind the method, read about the [ideal gas law](https://en.wikipedia.org/wiki/Ideal_gas_law)
/// (Wikipedia).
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
/// * [`crate::si32::dry_air_enthalpy`]: the `f32` sibling.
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
/// # How it fits
///
/// Its inverse is [`dry_air_density`]. For humid air use [`moist_air_volume`], which adds the
/// effect of the water. For the idea behind the method, read about the [ideal gas
/// law](https://en.wikipedia.org/wiki/Ideal_gas_law) (Wikipedia).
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
/// # How it fits
///
/// It is the reverse of [`moist_air_enthalpy`] for the humidity ratio. The sibling
/// [`t_dry_bulb_from_enthalpy_and_hum_ratio`] solves for the temperature.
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
/// # How it fits
///
/// It chains [`vap_pres_from_rel_hum`] and [`hum_ratio_from_vap_pres`]. Reverse it with
/// [`rel_hum_from_hum_ratio`]. The result feeds [`moist_air_enthalpy`], [`moist_air_volume`] and
/// [`t_wet_bulb_from_hum_ratio`].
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
/// # How it fits
///
/// It is the reverse of [`specific_hum_from_hum_ratio`]. Its result feeds functions such as
/// [`moist_air_enthalpy`] and [`t_wet_bulb_from_hum_ratio`]. For the idea behind the method, read
/// about the [specific humidity](https://en.wikipedia.org/wiki/Specific_humidity) (Wikipedia).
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
/// # How it fits
///
/// It chains [`vap_pres_from_t_dew_point`] and [`hum_ratio_from_vap_pres`]. The reverse is
/// [`t_dew_point_from_hum_ratio`]. For the idea behind the method, read about the [dew
/// point](https://en.wikipedia.org/wiki/Dew_point) (Wikipedia).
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
/// * [`hum_ratio_from_rel_hum`]: the same quantity from a relative humidity.
/// * [`crate::batch::hum_ratio_from_vap_pres`]: the batch form.
/// * [`crate::si32::hum_ratio_from_vap_pres`]: the `f32` sibling.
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
/// # How it fits
///
/// It builds on [`moist_air_volume`]. For dry air use [`dry_air_density`].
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
/// # Usage
///
/// Use for m3 per kg of dry air, for example to turn a volume flow into a dry-air mass flow.
/// For kg of moist air per m3 use [`moist_air_density`]; it is not simply the reciprocal.
/// Inputs: degC (tested -100 to 200), kg/kg (0 upward), Pa (tested 1000 to 1000000).
/// f32: [`crate::si32::moist_air_volume`] is within the greater of the f64 tolerance and 2 ulps.
/// Common mistakes: humidity ratio in g/kg, or pressure in kPa.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if `hum_ratio` is negative, `pressure` is zero or below, `t_dry_bulb` is at
///   or below absolute zero, or the result would overflow.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{moist_air_volume, t_dry_bulb_from_moist_air_volume_and_hum_ratio};
///
/// let volume = moist_air_volume(25.0, 0.01, 101_325.0)?;
/// let t = t_dry_bulb_from_moist_air_volume_and_hum_ratio(volume, 0.01, 101_325.0)?;
/// assert!((t - 25.0).abs() < 1e-9);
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
/// * [`dry_air_volume`]: the same quantity for dry air.
/// * [`moist_air_density`]: mass of moist air per volume.
/// * [`t_dry_bulb_from_moist_air_volume_and_hum_ratio`]: the inverse.
/// * [`crate::si32::moist_air_volume`]: the f32 sibling.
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
/// # Usage
///
/// Use when you hold a humidity ratio; with a vapour pressure use [`rel_hum_from_vap_pres`].
/// Inputs: degC (-100 to 200), kg/kg (0 upward), Pa (tested 1000 to 1000000).
/// f32: [`crate::si32::rel_hum_from_hum_ratio`] is within the greater of the f64 tolerance and
/// 2 ulps.
/// Common mistakes: reading the result as percent (it is a fraction), or expecting a cap at 1:
/// a supersaturated input gives a value above 1.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if `hum_ratio` is negative, `pressure` is zero or below, `t_dry_bulb` is
///   outside -100 to 200, or the result would overflow.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{hum_ratio_from_rel_hum, rel_hum_from_hum_ratio};
///
/// let hum_ratio = hum_ratio_from_rel_hum(25.0, 0.5, 101_325.0)?;
/// let rel_hum = rel_hum_from_hum_ratio(25.0, hum_ratio, 101_325.0)?;
/// assert!((rel_hum - 0.5).abs() < 1e-9);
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
/// * [`hum_ratio_from_rel_hum`]: the inverse.
/// * [`rel_hum_from_vap_pres`]: from vapour pressure, no total pressure needed.
/// * [`degree_of_saturation`]: ratio of humidity ratios, not of vapour pressures.
/// * [`crate::si32::rel_hum_from_hum_ratio`]: the f32 sibling.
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
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. Valid from -100 to 200.
/// * `t_dew_point`: Dew-point temperature, in degC. Valid from -100 to 200.
///
/// # Returns
///
/// Relative humidity, fraction, in 1.
///
/// # Usage
///
/// Use with a dew-point reading (chilled-mirror sensor); for a wet-bulb reading use
/// [`rel_hum_from_t_wet_bulb`]. No total pressure is needed.
/// Inputs: both temperatures in degC, -100 to 200; the dew point not above the dry bulb.
/// f32: [`crate::si32::rel_hum_from_t_dew_point`] is within the greater of the f64 tolerance and
/// 2 ulps.
/// Common mistakes: swapping the two temperatures, or reading the fraction as percent.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if a temperature is outside -100 to 200;
/// * `inconsistent_inputs` if `t_dew_point` is above `t_dry_bulb`.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{rel_hum_from_t_dew_point, t_dew_point_from_rel_hum};
///
/// let t_dew_point = t_dew_point_from_rel_hum(25.0, 0.5)?;
/// let rel_hum = rel_hum_from_t_dew_point(25.0, t_dew_point)?;
/// assert!((rel_hum - 0.5).abs() < 1e-9);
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
/// * [`t_dew_point_from_rel_hum`]: the inverse.
/// * [`rel_hum_from_t_wet_bulb`]: from a wet-bulb temperature.
/// * [`vap_pres_from_t_dew_point`]: the vapour pressure behind the ratio.
/// * [`crate::si32::rel_hum_from_t_dew_point`]: the f32 sibling.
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
/// # Usage
///
/// Use with psychrometer readings (dry and wet bulb); with a dew point use
/// [`rel_hum_from_t_dew_point`].
/// Inputs: temperatures in degC (-100 to 200), wet bulb not above dry bulb; Pa (tested 1000 to
/// 1000000).
/// f32: [`crate::si32::rel_hum_from_t_wet_bulb`] is within the greater of the f64 tolerance and
/// 2 ulps.
/// Common mistakes: passing a dew point as the wet bulb, or pressure in kPa.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if a temperature is outside -100 to 200 or `pressure` is zero or below;
/// * `inconsistent_inputs` if `t_wet_bulb` is above `t_dry_bulb`, or the saturation pressure at
///   the wet bulb is not below `pressure`.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{rel_hum_from_t_wet_bulb, t_wet_bulb_from_rel_hum};
///
/// let t_wet_bulb = t_wet_bulb_from_rel_hum(25.0, 0.5, 101_325.0)?;
/// let rel_hum = rel_hum_from_t_wet_bulb(25.0, t_wet_bulb, 101_325.0)?;
/// assert!((rel_hum - 0.5).abs() < 1e-9);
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
/// * [`t_wet_bulb_from_rel_hum`]: the inverse.
/// * [`rel_hum_from_t_dew_point`]: from a dew point.
/// * [`hum_ratio_from_t_wet_bulb`]: humidity ratio from the same readings.
/// * [`crate::si32::rel_hum_from_t_wet_bulb`]: the f32 sibling.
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
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. Valid from -100 to 200.
/// * `vap_pres`: Partial pressure of water vapour in moist air, in Pa. Valid from 0 upward.
///
/// # Returns
///
/// Relative humidity, fraction, in 1.
///
/// # Usage
///
/// Use when you hold the water vapour partial pressure; with a humidity ratio use
/// [`rel_hum_from_hum_ratio`].
/// Inputs: degC (-100 to 200), vapour pressure in Pa (0 upward).
/// f32: [`crate::si32::rel_hum_from_vap_pres`] is within the greater of the f64 tolerance and
/// 2 ulps.
/// Common mistakes: vapour pressure in hPa or kPa, or expecting a cap at 1: a vapour pressure
/// above saturation gives a value above 1.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if `vap_pres` is negative, `t_dry_bulb` is outside -100 to 200, or the
///   result would overflow.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{rel_hum_from_vap_pres, sat_vap_pres};
///
/// let half_of_saturation = 0.5 * sat_vap_pres(25.0)?;
/// let rel_hum = rel_hum_from_vap_pres(25.0, half_of_saturation)?;
/// assert!((rel_hum - 0.5).abs() < 1e-9);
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
/// * [`vap_pres_from_rel_hum`]: the inverse.
/// * [`sat_vap_pres`]: the denominator of the ratio.
/// * [`rel_hum_from_hum_ratio`]: from a humidity ratio and total pressure.
/// * [`crate::si32::rel_hum_from_vap_pres`]: the f32 sibling.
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
/// # Usage
///
/// Use for the enthalpy of air at 100 % relative humidity, such as on the saturation line of a
/// chart; for any other humidity use [`moist_air_enthalpy`].
/// Inputs: degC (-100 to 200), Pa (tested 1000 to 1000000). The result is J per kg of dry air.
/// f32: [`crate::si32::sat_air_enthalpy`] is within the greater of the f64 tolerance and 2 ulps.
/// Common mistakes: reading J/kg as kJ/kg, or a temperature that boils water at `pressure`.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if `t_dry_bulb` is outside -100 to 200 or `pressure` is zero or below;
/// * `inconsistent_inputs` if the saturation pressure is not below `pressure`.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{moist_air_enthalpy, sat_air_enthalpy, sat_hum_ratio};
///
/// let enthalpy = sat_air_enthalpy(25.0, 101_325.0)?;
/// let by_parts = moist_air_enthalpy(25.0, sat_hum_ratio(25.0, 101_325.0)?)?;
/// assert!((enthalpy - by_parts).abs() <= 1e-9 * by_parts.abs());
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
/// * [`moist_air_enthalpy`]: any humidity ratio.
/// * [`sat_hum_ratio`]: the humidity ratio used here.
/// * [`dry_air_enthalpy`]: without water vapour.
/// * [`crate::si32::sat_air_enthalpy`]: the f32 sibling.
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
/// # Usage
///
/// Use for the most water that air can hold, per kg of dry air; for unsaturated air use
/// [`hum_ratio_from_rel_hum`].
/// Inputs: degC (-100 to 200), Pa (tested 1000 to 1000000).
/// f32: [`crate::si32::sat_hum_ratio`] is within the greater of the f64 tolerance and 2 ulps.
/// Common mistakes: reading kg/kg as g/kg, pressure in kPa, or a temperature that boils water
/// at `pressure`.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if `t_dry_bulb` is outside -100 to 200 or `pressure` is zero or below;
/// * `inconsistent_inputs` if the saturation pressure is not below `pressure`.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{hum_ratio_from_rel_hum, sat_hum_ratio};
///
/// let saturated = sat_hum_ratio(25.0, 101_325.0)?;
/// let at_full_humidity = hum_ratio_from_rel_hum(25.0, 1.0, 101_325.0)?;
/// assert!((saturated - at_full_humidity).abs() <= 1e-9 * saturated);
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
/// * [`hum_ratio_from_rel_hum`]: any relative humidity.
/// * [`sat_vap_pres`]: the saturation pressure behind it.
/// * [`degree_of_saturation`]: a humidity ratio divided by this one.
/// * [`crate::si32::sat_hum_ratio`]: the f32 sibling.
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
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. Valid from -100 to 200.
///
/// # Returns
///
/// Saturation vapour pressure, in Pa.
///
/// # Usage
///
/// Use for the vapour pressure at saturation; for a given relative humidity use
/// [`vap_pres_from_rel_hum`].
/// Input: degC, -100 to 200. Below the triple point the ice equation applies.
/// f32: [`crate::si32::sat_vap_pres`] is within the greater of the f64 tolerance and 2 ulps.
/// Common mistakes: a temperature in kelvin, or reading Pa as kPa.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if `t_dry_bulb` is NaN or infinite;
/// * `out_of_range` if `t_dry_bulb` is outside -100 to 200.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{sat_vap_pres, vap_pres_from_t_dew_point};
///
/// // Saturated air has its dew point at the dry-bulb temperature.
/// let pressure = sat_vap_pres(25.0)?;
/// let at_dew_point = vap_pres_from_t_dew_point(25.0)?;
/// assert!((pressure - at_dew_point).abs() <= 1e-9 * pressure);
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
/// * [`vap_pres_from_rel_hum`]: this value times the relative humidity.
/// * [`sat_hum_ratio`]: saturation as a humidity ratio.
/// * [`t_dew_point_from_vap_pres`]: temperature from a vapour pressure.
/// * [`crate::si32::sat_vap_pres`]: the f32 sibling.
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
/// # Usage
///
/// Use to reduce a barometer reading to sea level, as weather reports do; for the opposite use
/// [`station_pressure`], and with no observation use [`standard_atm_pressure`].
/// Inputs: Pa (tested 30000 to 110000), m (tested -500 to 10000), degC (tested -100 to 200).
/// f32: [`crate::si32::sea_level_pressure`] is within the greater of the f64 tolerance and
/// 2 ulps.
/// Common mistakes: altitude in feet, or pressure in hPa.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if the mean temperature of the air column, found from `t_dry_bulb` and
///   `altitude`, is at or below absolute zero, or the result would overflow.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{sea_level_pressure, station_pressure};
///
/// let at_sea_level = sea_level_pressure(95_000.0, 500.0, 15.0)?;
/// let back = station_pressure(at_sea_level, 500.0, 15.0)?;
/// assert!((back - 95_000.0).abs() <= 1e-9 * 95_000.0);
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
/// * [`station_pressure`]: the inverse.
/// * [`standard_atm_pressure`]: pressure from altitude alone.
/// * [`crate::si32::sea_level_pressure`]: the f32 sibling.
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
/// # Arguments
///
/// * `hum_ratio`: Humidity ratio, mass of water per mass of dry air, in kg/kg. Valid from 0
///   upward.
///
/// # Returns
///
/// Specific humidity, mass of water per mass of moist air, in kg/kg.
///
/// # Usage
///
/// Use when a model wants water per kg of moist air; most functions here want the humidity
/// ratio (per kg of dry air), see [`hum_ratio_from_specific_hum`].
/// Input: kg/kg, 0 upward; values below 1e-7 are raised to 1e-7.
/// f32: [`crate::si32::specific_hum_from_hum_ratio`] is within the greater of the f64 tolerance
/// and 2 ulps.
/// Common mistakes: input in g/kg, or treating the two quantities as equal.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if `hum_ratio` is NaN or infinite;
/// * `out_of_range` if `hum_ratio` is negative.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{hum_ratio_from_specific_hum, specific_hum_from_hum_ratio};
///
/// let specific_hum = specific_hum_from_hum_ratio(0.01)?;
/// assert!(specific_hum < 0.01);
/// assert!((hum_ratio_from_specific_hum(specific_hum)? - 0.01).abs() <= 1e-9 * 0.01);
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
/// * [`hum_ratio_from_specific_hum`]: the inverse.
/// * [`hum_ratio_from_vap_pres`]: humidity ratio from vapour pressure.
/// * [`crate::si32::specific_hum_from_hum_ratio`]: the f32 sibling.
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
/// # Arguments
///
/// * `altitude`: Altitude above sea level, in m. The source states no range. Tested from -500 to
///   10000.
///
/// # Returns
///
/// Pressure of the standard atmosphere at the altitude, in Pa.
///
/// # Usage
///
/// Use to estimate total pressure when no barometer reading exists; with a measured sea-level
/// pressure use [`station_pressure`].
/// Input: altitude in m (tested -500 to 10000).
/// f32: [`crate::si32::standard_atm_pressure`] is within the greater of the f64 tolerance and
/// 2 ulps.
/// Common mistakes: altitude in feet, or treating the result as today's weather.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if `altitude` is NaN or infinite;
/// * `out_of_range` if `altitude` is so high that the base of the formula is negative, or the
///   result would overflow.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::standard_atm_pressure;
///
/// let at_sea_level = standard_atm_pressure(0.0)?;
/// assert!((at_sea_level - 101_325.0).abs() <= 1e-9 * 101_325.0);
/// assert!(standard_atm_pressure(1500.0)? < at_sea_level);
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
/// * [`standard_atm_temperature`]: temperature of the same atmosphere.
/// * [`station_pressure`]: from an observed sea-level pressure.
/// * [`crate::si32::standard_atm_pressure`]: the f32 sibling.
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
/// # Arguments
///
/// * `altitude`: Altitude above sea level, in m. The source states no range. Tested from -500 to
///   10000.
///
/// # Returns
///
/// Temperature of the standard atmosphere at the altitude, in degC.
///
/// # Usage
///
/// Use for the design temperature of the standard atmosphere, not for a measured air
/// temperature; for the pressure use [`standard_atm_pressure`].
/// Input: altitude in m (tested -500 to 10000); the formula is linear and is not capped.
/// f32: [`crate::si32::standard_atm_temperature`] is within the greater of the f64 tolerance
/// and 2 ulps.
/// Common mistakes: altitude in feet, or reading the result as kelvin.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if `altitude` is NaN or infinite.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::standard_atm_temperature;
///
/// assert!((standard_atm_temperature(0.0)? - 15.0).abs() < 1e-9);
/// assert!(standard_atm_temperature(1500.0)? < 15.0);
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
/// * [`standard_atm_pressure`]: pressure of the same atmosphere.
/// * [`t_kelvin_from_t_celsius`]: the result in kelvin.
/// * [`crate::si32::standard_atm_temperature`]: the f32 sibling.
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
/// # Usage
///
/// Use to get the actual pressure at a site from a reported sea-level pressure; for the
/// opposite use [`sea_level_pressure`].
/// Inputs: Pa (tested 30000 to 110000), m (tested -500 to 10000), degC (tested -100 to 200).
/// f32: [`crate::si32::station_pressure`] is within the greater of the f64 tolerance and 2 ulps.
/// Common mistakes: passing a station reading as the sea-level pressure, or pressure in hPa.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if the mean temperature of the air column, found from `t_dry_bulb` and
///   `altitude`, is at or below absolute zero, or the result would overflow.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{sea_level_pressure, station_pressure};
///
/// let at_site = station_pressure(101_325.0, 500.0, 15.0)?;
/// assert!(at_site < 101_325.0);
/// let back = sea_level_pressure(at_site, 500.0, 15.0)?;
/// assert!((back - 101_325.0).abs() <= 1e-9 * 101_325.0);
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
/// * [`sea_level_pressure`]: the inverse.
/// * [`standard_atm_pressure`]: pressure from altitude alone.
/// * [`crate::si32::station_pressure`]: the f32 sibling.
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

/// Convert a temperature from kelvin to degrees Celsius.
///
/// Changes a temperature from kelvin to degrees Celsius. Use it to show an absolute temperature
/// in a common scale.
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
/// # Usage
///
/// Use before other functions of this module when your data is in kelvin; for the opposite use
/// [`t_kelvin_from_t_celsius`].
/// Input: K (tested 173.15 to 473.15). Negative kelvin values are not rejected.
/// f32: [`crate::si32::t_celsius_from_t_kelvin`] is within the greater of the f64 tolerance and
/// 2 ulps.
/// Common mistakes: passing a Celsius value, or converting a temperature difference.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if `t_kelvin` is NaN or infinite.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::t_celsius_from_t_kelvin;
///
/// assert!((t_celsius_from_t_kelvin(298.15)? - 25.0).abs() < 1e-9);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// It undoes [`t_kelvin_from_t_celsius`]. Use it to show a kelvin value, for example from a
/// gas-law step, in degrees Celsius. The air functions, such as [`sat_vap_pres`], take degrees
/// Celsius. For the idea behind the method, read about the
/// [kelvin](https://en.wikipedia.org/wiki/Kelvin) (Wikipedia).
///
/// # See also
///
/// * [`t_kelvin_from_t_celsius`]: the inverse.
/// * [`crate::si32::t_celsius_from_t_kelvin`]: the f32 sibling.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetTCelsiusFromTKelvin` and its docstring
///   (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#t_celsius_from_t_kelvin`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetTCelsiusFromTKelvin and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn t_celsius_from_t_kelvin(t_kelvin: f64) -> Result<f64, Error> {
    crate::system::shift("t_kelvin", t_kelvin, -273.15)
}

/// Dew-point temperature from dry-bulb temperature, humidity ratio and pressure.
///
/// Tells you the dew point when you know how much water the air holds by mass. Use it when your
/// data is a humidity ratio.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// Calculated dew-point and wet-bulb temperatures meet a solver tolerance of 1e-9 K.
/// The calculation always terminates.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. Valid from -100 to 200,
///   checked through the saturation-pressure calls in the solver chain.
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
/// # Usage
///
/// Use for the condensation temperature when you hold a humidity ratio; with relative humidity
/// use [`t_dew_point_from_rel_hum`]. The result is not above `t_dry_bulb`.
/// Inputs: degC (tested -100 to 200), kg/kg (0 upward), Pa (tested 1000 to 1000000).
/// f32: [`crate::si32::t_dew_point_from_hum_ratio`] is within the greater of the f64 tolerance
/// and 2 ulps.
/// Common mistakes: humidity ratio in g/kg, or pressure in kPa.
///
/// # Errors
///
/// Returns an [`Error`] of kind:
///
/// * `non_finite` if an input is NaN or infinite;
/// * `out_of_range` if `hum_ratio` is negative, `pressure` is zero or below, `t_dry_bulb` is
///   outside -100 to 200, or the vapour pressure that follows from `hum_ratio` and `pressure`
///   has no dew point in -100 to 200;
/// * `no_convergence` if the solver ends without meeting its tolerance (it always ends: the
///   iteration is capped).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{hum_ratio_from_t_dew_point, t_dew_point_from_hum_ratio};
///
/// let hum_ratio = hum_ratio_from_t_dew_point(10.0, 101_325.0)?;
/// let t_dew_point = t_dew_point_from_hum_ratio(25.0, hum_ratio, 101_325.0)?;
/// assert!((t_dew_point - 10.0).abs() < 1e-9);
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
/// * [`hum_ratio_from_t_dew_point`]: the inverse.
/// * [`t_dew_point_from_rel_hum`]: from relative humidity.
/// * [`t_dew_point_from_vap_pres`]: from vapour pressure.
/// * [`crate::si32::t_dew_point_from_hum_ratio`]: the f32 sibling.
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
/// Calculated dew-point and wet-bulb temperatures meet a solver tolerance of 1e-9 K.
/// The calculation always terminates.
///
/// # Usage
///
/// Use with a humidity reading. With a vapour pressure, use [`t_dew_point_from_vap_pres`];
/// with a wet bulb, use [`t_dew_point_from_t_wet_bulb`]. `t_dry_bulb` is in degC (-100 to
/// 200); `rel_hum` is a fraction (0 to 1), not percent. A `rel_hum` of 0, or very near 0,
/// has no dew point.
/// `si32::t_dew_point_from_rel_hum` takes `f32`, computes in `f64`, rounds once; keep `f64` for full precision.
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
/// * `out_of_range` if `t_dry_bulb` or `rel_hum` is outside its range (for example 50 for
///   50 %), or `rel_hum` gives a vapour pressure below saturation at -100 degC;
/// * `no_convergence` if the solver ends without meeting its tolerance (the iteration is capped).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{rel_hum_from_t_dew_point, t_dew_point_from_rel_hum};
///
/// let t_dew_point = t_dew_point_from_rel_hum(25.0, 0.5)?;
/// assert!((rel_hum_from_t_dew_point(25.0, t_dew_point)? - 0.5).abs() <= 1e-8);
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
/// * [`rel_hum_from_t_dew_point`]: the inverse.
/// * [`t_dew_point_from_vap_pres`]: from vapour pressure.
/// * [`t_wet_bulb_from_rel_hum`]: wet bulb from the same inputs.
/// * [`si32::t_dew_point_from_rel_hum`](crate::si32::t_dew_point_from_rel_hum): the `f32` form.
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
/// Calculated dew-point and wet-bulb temperatures meet a solver tolerance of 1e-9 K.
/// The calculation always terminates.
///
/// # Usage
///
/// Use with psychrometer readings. With relative humidity, use
/// [`t_dew_point_from_rel_hum`]. Temperatures are in degC: `t_wet_bulb` from -100 to 200 and
/// not above `t_dry_bulb` (do not swap them); `t_dry_bulb` tested from -100 to 200.
/// `pressure` is the total pressure in Pa (tested 1000 to 1000000), not kPa or hPa.
/// `si32::t_dew_point_from_t_wet_bulb` takes `f32`, computes in `f64`, rounds once; keep `f64` for full precision.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. Valid from -100 to 200,
///   checked through the saturation-pressure calls in the solver chain.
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
/// * `out_of_range` if a temperature the calculation needs is outside -100 to 200 degC, or
///   `pressure` is zero or below;
/// * `inconsistent_inputs` if `t_wet_bulb` is above `t_dry_bulb`, or `pressure` is not above
///   the saturation pressure the calculation needs;
/// * `no_convergence` if the solver ends without meeting its tolerance (the iteration is capped).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{
///     hum_ratio_from_t_wet_bulb, t_dew_point_from_hum_ratio, t_dew_point_from_t_wet_bulb,
/// };
///
/// let t_dew_point = t_dew_point_from_t_wet_bulb(25.0, 18.0, 101325.0)?;
/// let hum_ratio = hum_ratio_from_t_wet_bulb(25.0, 18.0, 101325.0)?;
/// let expected = t_dew_point_from_hum_ratio(25.0, hum_ratio, 101325.0)?;
/// assert!((t_dew_point - expected).abs() <= 1e-8);
/// # Ok::<(), ricemath_psychro::Error>(())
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
/// * [`t_wet_bulb_from_t_dew_point`]: the inverse.
/// * [`t_dew_point_from_rel_hum`]: from relative humidity.
/// * [`t_dew_point_from_hum_ratio`]: from humidity ratio.
/// * [`si32::t_dew_point_from_t_wet_bulb`](crate::si32::t_dew_point_from_t_wet_bulb): the `f32` form.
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
/// Calculated dew-point and wet-bulb temperatures meet a solver tolerance of 1e-9 K.
/// The calculation always terminates.
///
/// # Usage
///
/// Use when you know the water vapour partial pressure. With relative humidity, use
/// [`t_dew_point_from_rel_hum`]. `t_dry_bulb` is in degC (-100 to 200); `vap_pres` is in Pa
/// (0.001405102 to 1555074), not kPa and not the total pressure. The result is never above
/// `t_dry_bulb`: a supersaturated `vap_pres` gives `t_dry_bulb`, not an error.
/// `si32::t_dew_point_from_vap_pres` takes `f32`, computes in `f64`, rounds once; keep `f64` for full precision.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. Valid from -100 to 200,
///   checked through the saturation-pressure calls in the solver chain.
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
/// * `out_of_range` if `vap_pres` or `t_dry_bulb` is outside the range given above;
/// * `no_convergence` if the solver ends without meeting its tolerance (the iteration is capped).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{t_dew_point_from_vap_pres, vap_pres_from_t_dew_point};
///
/// let vap_pres = vap_pres_from_t_dew_point(10.0)?;
/// let t_dew_point = t_dew_point_from_vap_pres(25.0, vap_pres)?;
/// assert!((t_dew_point - 10.0).abs() <= 1e-8);
/// # Ok::<(), ricemath_psychro::Error>(())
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
/// * [`vap_pres_from_t_dew_point`]: the inverse.
/// * [`t_dew_point_from_rel_hum`]: from relative humidity.
/// * [`t_dew_point_from_hum_ratio`]: from humidity ratio and total pressure.
/// * [`si32::t_dew_point_from_vap_pres`](crate::si32::t_dew_point_from_vap_pres): the `f32` form.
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
/// # Usage
///
/// Use to get the temperature after an energy balance. With specific volume, use
/// [`t_dry_bulb_from_moist_air_volume_and_hum_ratio`]. `enthalpy` is in J per kg of dry air
/// (tested -60000 to 2400000), not kJ/kg. `hum_ratio` is in kg/kg (0 upward), not g/kg;
/// values below 1e-7 are raised to 1e-7.
/// `si32::t_dry_bulb_from_enthalpy_and_hum_ratio` takes `f32`, computes in `f64`, rounds once; keep `f64` for full precision.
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
/// * `out_of_range` if `hum_ratio` is negative, or the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{moist_air_enthalpy, t_dry_bulb_from_enthalpy_and_hum_ratio};
///
/// let enthalpy = moist_air_enthalpy(25.0, 0.01)?;
/// let t_dry_bulb = t_dry_bulb_from_enthalpy_and_hum_ratio(enthalpy, 0.01)?;
/// assert!((t_dry_bulb - 25.0).abs() <= 1e-9);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// It is the reverse of [`moist_air_enthalpy`] for the temperature. The sibling
/// [`hum_ratio_from_enthalpy_and_t_dry_bulb`] solves for the humidity ratio instead.
///
/// # See also
///
/// * [`moist_air_enthalpy`]: the inverse.
/// * [`hum_ratio_from_enthalpy_and_t_dry_bulb`]: solves for humidity ratio instead.
/// * [`batch::t_dry_bulb_from_enthalpy_and_hum_ratio`](crate::batch::t_dry_bulb_from_enthalpy_and_hum_ratio): the batch form.
/// * [`si32::t_dry_bulb_from_enthalpy_and_hum_ratio`](crate::si32::t_dry_bulb_from_enthalpy_and_hum_ratio): the `f32` form.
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
/// # Usage
///
/// Use when the specific volume is known. With enthalpy, use
/// [`t_dry_bulb_from_enthalpy_and_hum_ratio`]. `volume` is in m3 per kg of dry air (tested
/// 0.5 to 1.5), not a density. `hum_ratio` is in kg/kg (0 upward; below 1e-7 is raised).
/// `pressure` is the total pressure in Pa (tested 1000 to 1000000), not kPa or hPa.
/// `si32::t_dry_bulb_from_moist_air_volume_and_hum_ratio` takes `f32`, computes in `f64`, rounds once; keep `f64` for full precision.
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
/// * `out_of_range` if `hum_ratio` is negative, `pressure` is zero or below, or the result is
///   not finite.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{moist_air_volume, t_dry_bulb_from_moist_air_volume_and_hum_ratio};
///
/// let volume = moist_air_volume(25.0, 0.01, 101325.0)?;
/// let t_dry_bulb = t_dry_bulb_from_moist_air_volume_and_hum_ratio(volume, 0.01, 101325.0)?;
/// assert!((t_dry_bulb - 25.0).abs() <= 1e-9);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// It is the reverse of [`moist_air_volume`] for the temperature.
///
/// # See also
///
/// * [`moist_air_volume`]: the inverse.
/// * [`t_dry_bulb_from_enthalpy_and_hum_ratio`]: from enthalpy.
/// * [`si32::t_dry_bulb_from_moist_air_volume_and_hum_ratio`](crate::si32::t_dry_bulb_from_moist_air_volume_and_hum_ratio): the `f32` form.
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

/// Convert a temperature from degrees Celsius to kelvin.
///
/// Changes a temperature from degrees Celsius to kelvin. Use it when a formula needs absolute
/// temperature.
///
/// # Usage
///
/// Use for a formula that needs kelvin. The other functions of this module take degC, so do
/// not convert before you call them. `t_celsius` is in degC (tested -100 to 200). A common
/// mistake is to pass a value that is already in kelvin.
/// `si32::t_kelvin_from_t_celsius` takes `f32`, computes in `f64`, rounds once; keep `f64` for full precision.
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
/// * `non_finite` if the input is NaN or infinite.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::t_kelvin_from_t_celsius;
///
/// let t_kelvin = t_kelvin_from_t_celsius(25.0)?;
/// assert!((t_kelvin - 298.15).abs() <= 1e-9);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// Reverse it with [`t_celsius_from_t_kelvin`]. For the inch-pound system use
/// `t_rankine_from_t_fahrenheit`. The air functions below take degrees Celsius, so you rarely
/// call this function before them. For the idea behind the method, read about the
/// [kelvin](https://en.wikipedia.org/wiki/Kelvin) (Wikipedia).
///
/// # See also
///
/// * [`t_celsius_from_t_kelvin`]: the inverse.
/// * [`si32::t_kelvin_from_t_celsius`](crate::si32::t_kelvin_from_t_celsius): the `f32` form.
///
/// # Sources
///
/// * `PsychroLib` 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function `GetTKelvinFromTCelsius` and its docstring
///   (read: direct)
/// * Meyer D, Thevenard D (2019), `PsychroLib`: a library of psychrometric functions to calculate
///   thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, Summary (read:
///   direct); read as paper/paper.md of the `PsychroLib` repository at the commit above
///
/// See also: ASHRAE Handbook - Fundamentals (2017), ch. 1. Further reading only.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#t_kelvin_from_t_celsius`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetTKelvinFromTCelsius and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn t_kelvin_from_t_celsius(t_celsius: f64) -> Result<f64, Error> {
    crate::system::shift("t_celsius", t_celsius, 273.15)
}

/// Wet-bulb temperature from dry-bulb temperature, humidity ratio and pressure, by solving `PsychroLib` `GetHumRatioFromTWetBulb`.
///
/// Tells you what a wet-bulb thermometer would show, when you know how much water the air holds
/// by mass. Use it when your data is a humidity ratio.
///
/// The humidity ratio is floored at 1e-7: a smaller value is raised to it, not rejected.
///
/// Calculated dew-point and wet-bulb temperatures meet a solver tolerance of 1e-9 K.
/// The calculation always terminates.
///
/// # Usage
///
/// Use with a humidity ratio; else [`t_wet_bulb_from_rel_hum`] or
/// [`t_wet_bulb_from_t_dew_point`]. `t_dry_bulb` is in degC (tested -100 to 200);
/// `hum_ratio` is in kg/kg (0 upward, not g/kg; below 1e-7 is raised to 1e-7).
/// `pressure` is the total pressure in Pa (tested 1000 to 1000000), not kPa or hPa.
/// `si32::t_wet_bulb_from_hum_ratio` takes `f32`, computes in `f64`, rounds once; keep `f64` for full precision.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. Valid from -100 to 200,
///   checked through the saturation-pressure calls in the solver chain.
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
/// * `out_of_range` if `hum_ratio` is negative, `pressure` is zero or below, a temperature
///   the solver needs is outside -100 to 200 degC, or the vapour pressure has no dew point in
///   that range;
/// * `no_convergence` if the solver ends without meeting its tolerance (the iteration is capped).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{hum_ratio_from_t_wet_bulb, t_wet_bulb_from_hum_ratio};
///
/// let hum_ratio = hum_ratio_from_t_wet_bulb(25.0, 18.0, 101325.0)?;
/// let t_wet_bulb = t_wet_bulb_from_hum_ratio(25.0, hum_ratio, 101325.0)?;
/// assert!((t_wet_bulb - 18.0).abs() <= 1e-8);
/// # Ok::<(), ricemath_psychro::Error>(())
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
/// * [`hum_ratio_from_t_wet_bulb`]: the inverse.
/// * [`t_wet_bulb_from_rel_hum`]: from relative humidity.
/// * [`t_wet_bulb_from_t_dew_point`]: from dew point.
/// * [`si32::t_wet_bulb_from_hum_ratio`](crate::si32::t_wet_bulb_from_hum_ratio): the `f32` form.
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
/// Calculated dew-point and wet-bulb temperatures meet a solver tolerance of 1e-9 K.
/// The calculation always terminates.
///
/// # Usage
///
/// Use with a humidity reading. With a humidity ratio, use [`t_wet_bulb_from_hum_ratio`].
/// `t_dry_bulb` is in degC (-100 to 200); `rel_hum` is a fraction (0 to 1), not percent.
/// `pressure` is the total pressure in Pa (tested 1000 to 1000000), not kPa or hPa.
/// `si32::t_wet_bulb_from_rel_hum` takes `f32`, computes in `f64`, rounds once; keep `f64` for full precision.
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
/// * `out_of_range` if `t_dry_bulb` or `rel_hum` is outside its range, `pressure` is zero or
///   below, or the solver needs a temperature outside -100 to 200 degC;
/// * `inconsistent_inputs` if the vapour pressure is not below `pressure`;
/// * `no_convergence` if the solver ends without meeting its tolerance (the iteration is capped).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{
///     hum_ratio_from_rel_hum, t_wet_bulb_from_hum_ratio, t_wet_bulb_from_rel_hum,
/// };
///
/// let t_wet_bulb = t_wet_bulb_from_rel_hum(25.0, 0.5, 101325.0)?;
/// let hum_ratio = hum_ratio_from_rel_hum(25.0, 0.5, 101325.0)?;
/// let expected = t_wet_bulb_from_hum_ratio(25.0, hum_ratio, 101325.0)?;
/// assert!((t_wet_bulb - expected).abs() <= 1e-8);
/// # Ok::<(), ricemath_psychro::Error>(())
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
/// * [`rel_hum_from_t_wet_bulb`]: the inverse.
/// * [`t_wet_bulb_from_hum_ratio`]: from humidity ratio.
/// * [`t_dew_point_from_rel_hum`]: dew point from the same humidity.
/// * [`si32::t_wet_bulb_from_rel_hum`](crate::si32::t_wet_bulb_from_rel_hum): the `f32` form.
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
/// Calculated dew-point and wet-bulb temperatures meet a solver tolerance of 1e-9 K.
/// The calculation always terminates.
///
/// # Usage
///
/// Use with a dew-point reading. With relative humidity, use [`t_wet_bulb_from_rel_hum`].
/// Temperatures are in degC: `t_dew_point` from -100 to 200 and not above `t_dry_bulb` (do
/// not swap them); `t_dry_bulb` tested from -100 to 200.
/// `pressure` is the total pressure in Pa (tested 1000 to 1000000), not kPa or hPa.
/// `si32::t_wet_bulb_from_t_dew_point` takes `f32`, computes in `f64`, rounds once; keep `f64` for full precision.
///
/// # Arguments
///
/// * `t_dry_bulb`: Dry-bulb temperature, in degC. Valid from -100 to 200,
///   checked through the saturation-pressure calls in the solver chain.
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
/// * `out_of_range` if a temperature the calculation needs is outside -100 to 200 degC, or
///   `pressure` is zero or below;
/// * `inconsistent_inputs` if `t_dew_point` is above `t_dry_bulb`, or `pressure` is not above
///   the saturation pressure the calculation needs;
/// * `no_convergence` if the solver ends without meeting its tolerance (the iteration is capped).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{
///     hum_ratio_from_t_dew_point, t_wet_bulb_from_hum_ratio, t_wet_bulb_from_t_dew_point,
/// };
///
/// let t_wet_bulb = t_wet_bulb_from_t_dew_point(25.0, 10.0, 101325.0)?;
/// let hum_ratio = hum_ratio_from_t_dew_point(10.0, 101325.0)?;
/// let expected = t_wet_bulb_from_hum_ratio(25.0, hum_ratio, 101325.0)?;
/// assert!((t_wet_bulb - expected).abs() <= 1e-8);
/// # Ok::<(), ricemath_psychro::Error>(())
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
/// * [`t_dew_point_from_t_wet_bulb`]: the inverse.
/// * [`t_wet_bulb_from_rel_hum`]: from relative humidity.
/// * [`t_wet_bulb_from_hum_ratio`]: from humidity ratio.
/// * [`si32::t_wet_bulb_from_t_dew_point`](crate::si32::t_wet_bulb_from_t_dew_point): the `f32` form.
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
/// # Usage
///
/// Use with a humidity ratio; else [`vap_pres_from_rel_hum`] or
/// [`vap_pres_from_t_dew_point`]. `hum_ratio` is in kg/kg (0 upward, not g/kg; below 1e-7
/// is raised to 1e-7).
/// `pressure` is the total pressure in Pa (tested 1000 to 1000000), not kPa or hPa.
/// `si32::vap_pres_from_hum_ratio` takes `f32`, computes in `f64`, rounds once; keep `f64` for full precision.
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
/// * `out_of_range` if `hum_ratio` is negative or `pressure` is zero or below.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{hum_ratio_from_vap_pres, vap_pres_from_hum_ratio};
///
/// let hum_ratio = hum_ratio_from_vap_pres(1500.0, 101325.0)?;
/// let vap_pres = vap_pres_from_hum_ratio(hum_ratio, 101325.0)?;
/// assert!((vap_pres - 1500.0).abs() <= 1e-9 * 1500.0);
/// # Ok::<(), ricemath_psychro::Error>(())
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
/// * [`hum_ratio_from_vap_pres`]: the inverse.
/// * [`vap_pres_from_rel_hum`]: from relative humidity.
/// * [`vap_pres_from_t_dew_point`]: from dew point.
/// * [`si32::vap_pres_from_hum_ratio`](crate::si32::vap_pres_from_hum_ratio): the `f32` form.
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
/// # Usage
///
/// Use with temperature and relative humidity. With a humidity ratio, use
/// [`vap_pres_from_hum_ratio`]. `t_dry_bulb` is in degC (-100 to 200); `rel_hum` is a
/// fraction (0 to 1), not percent. The result is in Pa, not kPa.
/// `si32::vap_pres_from_rel_hum` takes `f32`, computes in `f64`, rounds once; keep `f64` for full precision.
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
/// * `out_of_range` if `t_dry_bulb` or `rel_hum` is outside its range (for example 50 for
///   50 %).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{sat_vap_pres, vap_pres_from_rel_hum};
///
/// let vap_pres = vap_pres_from_rel_hum(25.0, 0.5)?;
/// let expected = 0.5 * sat_vap_pres(25.0)?;
/// assert!((vap_pres - expected).abs() <= 1e-9 * expected);
/// # Ok::<(), ricemath_psychro::Error>(())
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
/// * [`rel_hum_from_vap_pres`]: the inverse.
/// * [`sat_vap_pres`]: the value at saturation.
/// * [`vap_pres_from_hum_ratio`]: from humidity ratio.
/// * [`si32::vap_pres_from_rel_hum`](crate::si32::vap_pres_from_rel_hum): the `f32` form.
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
/// # Usage
///
/// Use when the dew point is known. With relative humidity, use [`vap_pres_from_rel_hum`].
/// `t_dew_point` is in degC (-100 to 200). Pass the dew point, not the dry bulb: the dry
/// bulb gives the saturation pressure of the air. The result is in Pa.
/// `si32::vap_pres_from_t_dew_point` takes `f32`, computes in `f64`, rounds once; keep `f64` for full precision.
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
/// * `out_of_range` if `t_dew_point` is outside -100 to 200 degC.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{sat_vap_pres, vap_pres_from_t_dew_point};
///
/// let vap_pres = vap_pres_from_t_dew_point(10.0)?;
/// let expected = sat_vap_pres(10.0)?;
/// assert!((vap_pres - expected).abs() <= 1e-9 * expected);
/// # Ok::<(), ricemath_psychro::Error>(())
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
/// * [`t_dew_point_from_vap_pres`]: the inverse.
/// * [`vap_pres_from_rel_hum`]: from relative humidity.
/// * [`sat_vap_pres`]: same equations, read as saturation pressure.
/// * [`si32::vap_pres_from_t_dew_point`](crate::si32::vap_pres_from_t_dew_point): the `f32` form.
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
/// # Usage
///
/// Use for the drying power of air; for a ratio, use [`rel_hum_from_hum_ratio`].
/// `t_dry_bulb` is in degC (-100 to 200); `hum_ratio` is in kg/kg (0 upward, not g/kg;
/// below 1e-7 is raised). A supersaturated state gives a negative result, not an error.
/// `pressure` is the total pressure in Pa (tested 1000 to 1000000), not kPa or hPa.
/// `si32::vapor_pressure_deficit` takes `f32`, computes in `f64`, rounds once; keep `f64` for full precision.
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
/// * `out_of_range` if `t_dry_bulb` is outside its range, `hum_ratio` is negative, or
///   `pressure` is zero or below.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si::{sat_vap_pres, vap_pres_from_hum_ratio, vapor_pressure_deficit};
///
/// let deficit = vapor_pressure_deficit(25.0, 0.01, 101325.0)?;
/// let expected = sat_vap_pres(25.0)? - vap_pres_from_hum_ratio(0.01, 101325.0)?;
/// assert!((deficit - expected).abs() <= 1e-9 * expected);
/// # Ok::<(), ricemath_psychro::Error>(())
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
/// * [`sat_vap_pres`]: the saturation term alone.
/// * [`vap_pres_from_hum_ratio`]: the actual vapour pressure term.
/// * [`rel_hum_from_hum_ratio`]: the same state as a ratio.
/// * [`si32::vapor_pressure_deficit`](crate::si32::vapor_pressure_deficit): the `f32` form.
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
crate::uncertain::define_u_functions!(f64, crate::system::SI, "si");
crate::uncertain::scalar_u!(
    f64,
    crate::system::SI,
    "si",
    t_celsius_from_t_kelvin,
    t_celsius_from_t_kelvin_u,
    t_celsius_from_t_kelvin_propagate,
    [t_kelvin]
);
crate::uncertain::scalar_u!(
    f64,
    crate::system::SI,
    "si",
    t_kelvin_from_t_celsius,
    t_kelvin_from_t_celsius_u,
    t_kelvin_from_t_celsius_propagate,
    [t_celsius]
);
