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
/// let degree_of_saturation = si::degree_of_saturation(-60.0, 1e-05, 60000.0)?;
/// assert!((degree_of_saturation - (0.8918573258876672_f64)).abs() <= 1e-9 * (0.8918573258876672_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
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
/// let dry_air_density = si::dry_air_density(-60.0, 60000.0)?;
/// assert!((dry_air_density - (0.9806645268207115_f64)).abs() <= 1e-9 * (0.9806645268207115_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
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
/// let dry_air_enthalpy = si::dry_air_enthalpy(-60.0)?;
/// assert!((dry_air_enthalpy - (-60360.0_f64)).abs() <= 1e-9 * (-60360.0_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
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
/// let dry_air_volume = si::dry_air_volume(-60.0, 60000.0)?;
/// assert!((dry_air_volume - (1.019716705_f64)).abs() <= 1e-9 * (1.019716705_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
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
/// let hum_ratio = si::hum_ratio_from_enthalpy_and_t_dry_bulb(-20000.0, -60.0)?;
/// assert!((hum_ratio - (0.01689126977483887_f64)).abs() <= 1e-9 * (0.01689126977483887_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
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
/// let hum_ratio = si::hum_ratio_from_rel_hum(-60.0, 0.05, 60000.0)?;
/// assert!((hum_ratio - (5.606181866014698e-07_f64)).abs() <= 1e-9 * (5.606181866014698e-07_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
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
/// let hum_ratio = si::hum_ratio_from_specific_hum(0.0001)?;
/// assert!((hum_ratio - (0.00010001000100010001_f64)).abs() <= 1e-9 * (0.00010001000100010001_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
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
/// let hum_ratio = si::hum_ratio_from_t_dew_point(-70.0, 60000.0)?;
/// assert!((hum_ratio - (2.713713576726321e-06_f64)).abs() <= 1e-9 * (2.713713576726321e-06_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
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
/// let hum_ratio = si::hum_ratio_from_t_wet_bulb(-60.0, -65.0, 60000.0)?;
/// assert!((hum_ratio - (1e-07_f64)).abs() <= 1e-9 * (1e-07_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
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
/// let hum_ratio = si::hum_ratio_from_vap_pres(5.0, 60000.0)?;
/// assert!((hum_ratio - (5.1833069422451874e-05_f64)).abs() <= 1e-9 * (5.1833069422451874e-05_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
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
/// let moist_air_density = si::moist_air_density(-60.0, 1e-05, 60000.0)?;
/// assert!((moist_air_density - (0.9806585658687756_f64)).abs() <= 1e-9 * (0.9806585658687756_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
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
/// let moist_air_enthalpy = si::moist_air_enthalpy(-60.0, 1e-05)?;
/// assert!((moist_air_enthalpy - (-60336.106_f64)).abs() <= 1e-9 * (-60336.106_f64).abs());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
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
