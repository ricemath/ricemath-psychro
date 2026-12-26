//! Single-precision IP API, with the units and domains of [`crate::ip`].
//!
//! Under owner D45, every psychrometric family is a published-coefficient calculation:
//! exact conversions, closed formulas, iterative solvers, composites and bundles.
//! The solvers invert the published-coefficient saturation and wet-bulb formulas;
//! their callers follow the same f64 computation and final f32 rounding policy.
//!
//! Inputs are widened to `f64`; the complete calculation uses the f64 API.
//! Each successful scalar or state field is rounded to `f32` once at the end,
//! unless its specification states a precision exception. Errors are unchanged.
//! A finite f64 result outside the f32 range rounds to infinity; tiny results
//! may round to a subnormal or signed zero. The f64 accuracy bounds apply
//! before this final rounding, not to the returned f32 value.

use crate::{Error, MoistAir32, ip};

/// Single-precision version of [`ip::calc_from_rel_hum`].
///
/// Gives you the whole moist-air state in one call, when you know the temperature, the relative
/// humidity and the pressure. Use it when you need many properties at once.
///
/// # Usage
///
/// Compute a full [`MoistAir32`] state from relative humidity; use
/// [`hum_ratio_from_rel_hum`] when only the humidity ratio is needed.
/// `t_dry_bulb` is -148 to 392 °F; `rel_hum` is a fraction from 0 to 1, not percent.
/// `pressure` is positive psi (tested 0.145 to 145), above dry-bulb saturation pressure.
/// The humidity ratio is floored at 1e-7 lb/lb; very dry states may exceed the dew-point domain.
/// Inputs widen to f64 and outputs round once to f32; the spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs on fixture rows. Use the f64 sibling for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] for temperature outside -148 to 392 °F,
///   `rel_hum` outside 0 to 1, nonpositive pressure, or derived vapour pressure
///   outside the saturation-pressure range for -148 to 392 °F.
/// * [`crate::ErrorKind::InconsistentInputs`] if derived vapour pressure or
///   dry-bulb saturation pressure is at least the total pressure.
/// * [`crate::ErrorKind::NoConvergence`] if a dew-point or wet-bulb solve reaches
///   its iteration cap without meeting the tolerance.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::calc_from_rel_hum;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let pressure = 14.696_f32; // Total pressure in psi.
///     let state = calc_from_rel_hum(59.0, 0.5, pressure)?;
///     let expected = ricemath_psychro::ip::calc_from_rel_hum(59.0, 0.5, f64::from(pressure))?;
///     assert_eq!(state.hum_ratio, expected.hum_ratio as f32);
///     Ok(())
/// }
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
/// * [`calc_from_t_dew_point`] — state from a measured dew point.
/// * [`calc_from_t_wet_bulb`] — state from a measured wet bulb.
/// * [`hum_ratio_from_rel_hum`] — humidity ratio only.
/// * [`ip::calc_from_rel_hum`] — f64 calculation.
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
pub fn calc_from_rel_hum(
    t_dry_bulb: f32,
    rel_hum: f32,
    pressure: f32,
) -> Result<MoistAir32, Error> {
    ip::calc_from_rel_hum(
        f64::from(t_dry_bulb),
        f64::from(rel_hum),
        f64::from(pressure),
    )
    .map(MoistAir32::from)
}

/// Single-precision version of [`ip::calc_from_t_dew_point`].
///
/// Gives you the whole moist-air state in one call, when you know the temperature, the dew point
/// and the pressure. Use it when you need many properties at once.
///
/// # Usage
///
/// Compute a full [`MoistAir32`] state from a dew point; use
/// [`hum_ratio_from_t_dew_point`] when only the humidity ratio is needed.
/// `t_dry_bulb` and `t_dew_point` are -148 to 392 °F; dew point must not exceed dry bulb.
/// `pressure` is positive psi (tested 0.145 to 145), above dry-bulb saturation pressure.
/// Do not pass Celsius. Humidity ratios below 1e-7 lb/lb are raised to that floor.
/// Inputs widen to f64 and outputs round once to f32; the spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs on fixture rows. Use the f64 sibling for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] for either temperature outside -148 to 392 °F,
///   nonpositive pressure, or derived vapour pressure outside the saturation-pressure
///   range for -148 to 392 °F after the humidity-ratio floor is applied.
/// * [`crate::ErrorKind::InconsistentInputs`] if dew point exceeds dry bulb, or
///   saturation pressure at either temperature is at least the total pressure.
/// * [`crate::ErrorKind::NoConvergence`] if a dew-point or wet-bulb solve reaches
///   its iteration cap without meeting the tolerance.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::calc_from_t_dew_point;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let pressure = 14.696_f32; // Total pressure in psi.
///     let state = calc_from_t_dew_point(59.0, 32.0, pressure)?;
///     let expected = ricemath_psychro::ip::calc_from_t_dew_point(59.0, 32.0, f64::from(pressure))?;
///     assert_eq!(state.hum_ratio, expected.hum_ratio as f32);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It calls [`hum_ratio_from_t_dew_point`] and then the same steps as [`calc_from_rel_hum`]. The
/// third entry point is [`calc_from_t_wet_bulb`].
///
/// # See also
///
/// * [`calc_from_rel_hum`] — state from relative humidity.
/// * [`calc_from_t_wet_bulb`] — state from wet bulb.
/// * [`hum_ratio_from_t_dew_point`] — humidity ratio only.
/// * [`ip::calc_from_t_dew_point`] — f64 calculation.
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
    t_dry_bulb: f32,
    t_dew_point: f32,
    pressure: f32,
) -> Result<MoistAir32, Error> {
    ip::calc_from_t_dew_point(
        f64::from(t_dry_bulb),
        f64::from(t_dew_point),
        f64::from(pressure),
    )
    .map(MoistAir32::from)
}

/// Single-precision version of [`ip::calc_from_t_wet_bulb`].
///
/// Gives you the whole moist-air state in one call, when you know the dry-bulb and wet-bulb
/// temperatures and the pressure. Use it when you need many properties at once.
///
/// # Usage
///
/// Compute a full [`MoistAir32`] state from a wet bulb; use
/// [`hum_ratio_from_t_wet_bulb`] when only the humidity ratio is needed.
/// `t_dry_bulb` and `t_wet_bulb` are -148 to 392 °F; wet bulb must not exceed dry bulb.
/// `pressure` is positive psi (tested 0.145 to 145), above dry-bulb saturation pressure.
/// Humidity ratio is floored at 1e-7 lb/lb; the wet-bulb formula switches at 32 °F.
/// Inputs widen to f64 and outputs round once to f32; the spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs on fixture rows. Use the f64 sibling for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] for either temperature outside -148 to 392 °F,
///   nonpositive pressure, or derived vapour pressure outside the saturation-pressure
///   range for -148 to 392 °F.
/// * [`crate::ErrorKind::InconsistentInputs`] if wet bulb exceeds dry bulb, or
///   saturation pressure at either temperature is at least the total pressure.
/// * [`crate::ErrorKind::NoConvergence`] if the dew-point solve reaches its
///   iteration cap without meeting the tolerance.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::calc_from_t_wet_bulb;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let pressure = 14.696_f32; // Total pressure in psi.
///     let state = calc_from_t_wet_bulb(59.0, 59.0, pressure)?;
///     let expected = ricemath_psychro::ip::calc_from_t_wet_bulb(59.0, 59.0, f64::from(pressure))?;
///     assert_eq!(state.hum_ratio, expected.hum_ratio as f32);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It calls [`hum_ratio_from_t_wet_bulb`] and then the same steps as [`calc_from_rel_hum`]. The
/// other entry points are [`calc_from_t_dew_point`] and [`calc_from_rel_hum`].
///
/// # See also
///
/// * [`calc_from_rel_hum`] — state from relative humidity.
/// * [`calc_from_t_dew_point`] — state from dew point.
/// * [`hum_ratio_from_t_wet_bulb`] — humidity ratio only.
/// * [`ip::calc_from_t_wet_bulb`] — f64 calculation.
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
    t_dry_bulb: f32,
    t_wet_bulb: f32,
    pressure: f32,
) -> Result<MoistAir32, Error> {
    ip::calc_from_t_wet_bulb(
        f64::from(t_dry_bulb),
        f64::from(t_wet_bulb),
        f64::from(pressure),
    )
    .map(MoistAir32::from)
}

/// Single-precision version of [`ip::degree_of_saturation`].
///
/// Tells you how full of water the air is, compared with full air at the same temperature and
/// pressure. The answer is 0 for dry air and 1 for full air.
///
/// # Usage
///
/// Find the humidity ratio divided by its saturated value; use
/// [`rel_hum_from_hum_ratio`] for the vapour-pressure ratio called relative humidity.
/// `t_dry_bulb` is -148 to 392 °F; `hum_ratio` is nonnegative lb water/lb dry air.
/// `pressure` is positive psi (tested 0.145 to 145), above dry-bulb saturation pressure.
/// Humidity ratios below 1e-7 are floored; the result is not capped at 1.
/// Inputs widen to f64 and outputs round once to f32; the spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs on fixture rows. Use the f64 sibling for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] for temperature outside -148 to 392 °F,
///   negative humidity ratio, or nonpositive pressure.
/// * [`crate::ErrorKind::InconsistentInputs`] if dry-bulb saturation pressure is
///   at least the total pressure.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::degree_of_saturation;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let pressure = 14.696_f32; // Total pressure in psi.
///     let humidity = 0.01_f32;
///     let degree = degree_of_saturation(59.0, humidity, pressure)?;
///     let expected = ricemath_psychro::ip::degree_of_saturation(59.0, f64::from(humidity), f64::from(pressure))?;
///     assert_eq!(degree, expected as f32);
///     Ok(())
/// }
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
/// * [`rel_hum_from_hum_ratio`] — relative humidity instead.
/// * [`sat_hum_ratio`] — the saturated denominator.
/// * [`ip::degree_of_saturation`] — f64 calculation.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#degree_of_saturation`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetDegreeOfSaturation and its
///   docstring; read directly.
/// * ASHRAE (2009), ASHRAE Handbook - Fundamentals, chapter 1 (2009); missing; not read.
pub fn degree_of_saturation(t_dry_bulb: f32, hum_ratio: f32, pressure: f32) -> Result<f32, Error> {
    ip::degree_of_saturation(
        f64::from(t_dry_bulb),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::dry_air_density`].
///
/// Tells you the mass of 1 m3 of dry air, at a temperature and a pressure. Use it to turn an air
/// flow in volume into a flow in mass.
///
/// # Usage
///
/// Find dry-air mass per volume in lb/ft³; use [`moist_air_density`] for moist air.
/// `t_dry_bulb` is in °F, strictly above -459.67; `pressure` is positive psi.
/// The spec tests -148 to 392 °F and 0.145 to 145 psi, without imposing upper limits.
/// Do not pass absolute temperature in °R or pressure in Pa.
/// Inputs widen to f64 and outputs round once to f32; the spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs on fixture rows. Use the f64 sibling for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] for nonpositive pressure or temperature
///   at or below absolute zero (-459.67 °F).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::dry_air_density;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let pressure = 14.696_f32; // Total pressure in psi.
///     let density = dry_air_density(59.0, pressure)?;
///     let expected = ricemath_psychro::ip::dry_air_density(59.0, f64::from(pressure))?;
///     assert_eq!(density, expected as f32);
///     Ok(())
/// }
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
/// * [`dry_air_volume`] — volume per mass.
/// * [`moist_air_density`] — includes water vapour.
/// * [`ip::dry_air_density`] — f64 calculation.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#dry_air_density`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetDryAirDensity and its docstring;
///   read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn dry_air_density(t_dry_bulb: f32, pressure: f32) -> Result<f32, Error> {
    ip::dry_air_density(f64::from(t_dry_bulb), f64::from(pressure))
        .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::dry_air_enthalpy`].
///
/// Tells you the heat content of 1 kg of dry air at a temperature. Use it to size heating or
/// cooling.
///
/// # Usage
///
/// Find dry-air enthalpy in Btu/lb; use [`moist_air_enthalpy`] to include moisture.
/// `t_dry_bulb` is any finite temperature in °F; the spec tests -148 to 392 °F.
/// Do not pass Celsius or assume SI and IP enthalpy have the same reference zero.
/// Inputs widen to f64 and outputs round once to f32; the spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs on fixture rows. Use the f64 sibling for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::dry_air_enthalpy;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let enthalpy = dry_air_enthalpy(59.0)?;
///     let expected = ricemath_psychro::ip::dry_air_enthalpy(59.0)?;
///     assert_eq!(enthalpy, expected as f32);
///     Ok(())
/// }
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
/// * [`moist_air_enthalpy`] — includes water vapour.
/// * [`dry_air_volume`] — dry-air specific volume.
/// * [`ip::dry_air_enthalpy`] — f64 calculation.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#dry_air_enthalpy`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetDryAirEnthalpy and its docstring;
///   read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn dry_air_enthalpy(t_dry_bulb: f32) -> Result<f32, Error> {
    ip::dry_air_enthalpy(f64::from(t_dry_bulb)).map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::dry_air_volume`].
///
/// Tells you how much space 1 kg of dry air takes, at a temperature and a pressure. Use it to
/// size fans and ducts.
///
/// # Usage
///
/// Find dry-air specific volume in ft³/lb; use [`moist_air_volume`] for moist air.
/// `t_dry_bulb` is in °F, strictly above -459.67; `pressure` is positive psi.
/// The spec tests -148 to 392 °F and 0.145 to 145 psi, without imposing upper limits.
/// Do not pass °R or Pa. Extremely large results can round to f32 infinity.
/// Inputs widen to f64 and outputs round once to f32; the spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs on fixture rows. Use the f64 sibling for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] for nonpositive pressure or temperature
///   at or below absolute zero (-459.67 °F).
///
/// Rounding overflow returns `Ok` with signed infinity, not an error.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::dry_air_volume;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let pressure = 14.696_f32; // Total pressure in psi.
///     let volume = dry_air_volume(59.0, pressure)?;
///     let expected = ricemath_psychro::ip::dry_air_volume(59.0, f64::from(pressure))?;
///     assert_eq!(volume, expected as f32);
///     Ok(())
/// }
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
/// * [`dry_air_density`] — mass per volume.
/// * [`moist_air_volume`] — includes water vapour.
/// * [`ip::dry_air_volume`] — f64 calculation.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#dry_air_volume`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetDryAirVolume and its docstring; read
///   directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn dry_air_volume(t_dry_bulb: f32, pressure: f32) -> Result<f32, Error> {
    ip::dry_air_volume(f64::from(t_dry_bulb), f64::from(pressure))
        .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::hum_ratio_from_enthalpy_and_t_dry_bulb`].
///
/// Tells you the humidity ratio when you know the heat content and the air temperature. Use it to
/// undo a moist-air enthalpy calculation.
///
/// # Usage
///
/// Recover lb water/lb dry air from enthalpy; use [`hum_ratio_from_rel_hum`]
/// when humidity is measured as a relative fraction instead.
/// `enthalpy` is finite Btu/lb dry air (tested -15 to 1010); `t_dry_bulb` is finite °F
/// (tested -148 to 392), with `1061 + 0.444 * t_dry_bulb > 0`.
/// Results below 1e-7 are floored, even if negative. Do not use SI enthalpy values.
/// Inputs widen to f64 and outputs round once to f32; the spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs on fixture rows. Use the f64 sibling for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] if `1061 + 0.444 * t_dry_bulb` is
///   nonpositive (about -2390 °F or below).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::hum_ratio_from_enthalpy_and_t_dry_bulb;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let enthalpy = ricemath_psychro::ip32::moist_air_enthalpy(59.0, 0.01)?;
///     let ratio = hum_ratio_from_enthalpy_and_t_dry_bulb(enthalpy, 59.0)?;
///     let expected = ricemath_psychro::ip::hum_ratio_from_enthalpy_and_t_dry_bulb(f64::from(enthalpy), 59.0)?;
///     assert_eq!(ratio, expected as f32);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It is the reverse of [`moist_air_enthalpy`] for the humidity ratio. The sibling
/// [`t_dry_bulb_from_enthalpy_and_hum_ratio`] solves for the temperature.
///
/// # See also
///
/// * [`moist_air_enthalpy`] — forward enthalpy calculation.
/// * [`t_dry_bulb_from_enthalpy_and_hum_ratio`] — solve for temperature instead.
/// * [`ip::hum_ratio_from_enthalpy_and_t_dry_bulb`] — f64 calculation.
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
    enthalpy: f32,
    t_dry_bulb: f32,
) -> Result<f32, Error> {
    ip::hum_ratio_from_enthalpy_and_t_dry_bulb(f64::from(enthalpy), f64::from(t_dry_bulb))
        .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::hum_ratio_from_rel_hum`].
///
/// Tells you how many kg of water the air holds for each kg of dry air, when you know the
/// temperature, the relative humidity and the pressure. Use it when a sensor gives relative
/// humidity.
///
/// # Usage
///
/// Convert relative humidity to lb water/lb dry air; use [`calc_from_rel_hum`]
/// for a full state. `t_dry_bulb` is -148 to 392 °F; `rel_hum` is 0 to 1, not percent.
/// `pressure` is positive psi (tested 0.145 to 145), above the derived vapour pressure.
/// Results below 1e-7 are floored, including at zero relative humidity.
/// Inputs widen to f64 and outputs round once to f32; the spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs on fixture rows. Use the f64 sibling for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] for temperature outside -148 to 392 °F,
///   `rel_hum` outside 0 to 1, or nonpositive pressure.
/// * [`crate::ErrorKind::InconsistentInputs`] if `rel_hum` times dry-bulb
///   saturation pressure is at least the total pressure.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::hum_ratio_from_rel_hum;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let pressure = 14.696_f32; // Total pressure in psi.
///     let ratio = hum_ratio_from_rel_hum(59.0, 0.5, pressure)?;
///     let expected = ricemath_psychro::ip::hum_ratio_from_rel_hum(59.0, 0.5, f64::from(pressure))?;
///     assert_eq!(ratio, expected as f32);
///     Ok(())
/// }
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
/// * [`rel_hum_from_hum_ratio`] — inverse conversion.
/// * [`hum_ratio_from_t_dew_point`] — use a measured dew point.
/// * [`calc_from_rel_hum`] — full moist-air state.
/// * [`ip::hum_ratio_from_rel_hum`] — f64 calculation.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#hum_ratio_from_rel_hum`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetHumRatioFromRelHum and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn hum_ratio_from_rel_hum(t_dry_bulb: f32, rel_hum: f32, pressure: f32) -> Result<f32, Error> {
    ip::hum_ratio_from_rel_hum(
        f64::from(t_dry_bulb),
        f64::from(rel_hum),
        f64::from(pressure),
    )
    .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::hum_ratio_from_specific_hum`].
///
/// Changes a specific humidity into a humidity ratio. Use it when your data counts water per kg
/// of moist air.
///
/// # Usage
///
/// Convert water per moist air to water per dry air, both in lb/lb; use
/// [`specific_hum_from_hum_ratio`] for the reverse conversion.
/// `specific_hum` must be at least 0 and strictly below 1, not a percentage.
/// Results below 1e-7 are floored; specific humidity and humidity ratio are different quantities.
/// Inputs widen to f64 and outputs round once to f32; the spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs on fixture rows. Use the f64 sibling for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] if `specific_hum` is negative or at least 1.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::hum_ratio_from_specific_hum;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let humidity = 0.01_f32;
///     let ratio = hum_ratio_from_specific_hum(humidity)?;
///     let expected = ricemath_psychro::ip::hum_ratio_from_specific_hum(f64::from(humidity))?;
///     assert_eq!(ratio, expected as f32);
///     Ok(())
/// }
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
/// * [`specific_hum_from_hum_ratio`] — inverse conversion.
/// * [`hum_ratio_from_rel_hum`] — convert relative humidity instead.
/// * [`ip::hum_ratio_from_specific_hum`] — f64 calculation.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#hum_ratio_from_specific_hum`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetHumRatioFromSpecificHum and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn hum_ratio_from_specific_hum(specific_hum: f32) -> Result<f32, Error> {
    ip::hum_ratio_from_specific_hum(f64::from(specific_hum))
        .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::hum_ratio_from_t_dew_point`].
///
/// Tells you the humidity ratio of the air when you know its dew point and the pressure. Use it
/// when a dew-point sensor is your source.
///
/// # Usage
///
/// Convert dew point to lb water/lb dry air; use [`calc_from_t_dew_point`]
/// for a full state when dry bulb is also known. `t_dew_point` is -148 to 392 °F.
/// `pressure` is positive psi (tested 0.145 to 145), above dew-point saturation pressure.
/// Do not pass Celsius. Results below 1e-7 lb/lb are raised to that floor.
/// Inputs widen to f64 and outputs round once to f32; the spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs on fixture rows. Use the f64 sibling for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] for dew point outside -148 to 392 °F
///   or nonpositive pressure.
/// * [`crate::ErrorKind::InconsistentInputs`] if dew-point saturation pressure
///   is at least the total pressure.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::hum_ratio_from_t_dew_point;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let pressure = 14.696_f32; // Total pressure in psi.
///     let ratio = hum_ratio_from_t_dew_point(32.0, pressure)?;
///     let expected = ricemath_psychro::ip::hum_ratio_from_t_dew_point(32.0, f64::from(pressure))?;
///     assert_eq!(ratio, expected as f32);
///     Ok(())
/// }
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
/// * [`t_dew_point_from_hum_ratio`] — inverse with a dry-bulb bound.
/// * [`hum_ratio_from_rel_hum`] — use relative humidity.
/// * [`calc_from_t_dew_point`] — full moist-air state.
/// * [`ip::hum_ratio_from_t_dew_point`] — f64 calculation.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#hum_ratio_from_t_dew_point`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetHumRatioFromTDewPoint and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn hum_ratio_from_t_dew_point(t_dew_point: f32, pressure: f32) -> Result<f32, Error> {
    ip::hum_ratio_from_t_dew_point(f64::from(t_dew_point), f64::from(pressure))
        .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::hum_ratio_from_t_wet_bulb`].
///
/// Tells you the humidity ratio when you know the dry-bulb and wet-bulb temperatures and the
/// pressure. Use it when you have a wet-bulb thermometer.
///
/// # Usage
///
/// Convert wet bulb to lb water/lb dry air; use [`calc_from_t_wet_bulb`] for a full state.
/// `t_wet_bulb` is -148 to 392 °F and must not exceed finite `t_dry_bulb` in °F.
/// Dry bulb has no fixed range; the spec tests -148 to 392 °F.
/// `pressure` is positive psi (tested 0.145 to 145), above wet-bulb saturation pressure.
/// Results below 1e-7 are floored; the wet-bulb formula switches at 32 °F.
/// Inputs widen to f64 and outputs round once to f32; the spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs on fixture rows. Use the f64 sibling for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] for wet bulb outside -148 to 392 °F,
///   nonpositive pressure, or a nonpositive wet-bulb equation denominator.
/// * [`crate::ErrorKind::InconsistentInputs`] if wet bulb exceeds dry bulb,
///   or wet-bulb saturation pressure is at least the total pressure.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::hum_ratio_from_t_wet_bulb;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let pressure = 14.696_f32; // Total pressure in psi.
///     let ratio = hum_ratio_from_t_wet_bulb(59.0, 59.0, pressure)?;
///     let expected = ricemath_psychro::ip::hum_ratio_from_t_wet_bulb(59.0, 59.0, f64::from(pressure))?;
///     assert_eq!(ratio, expected as f32);
///     Ok(())
/// }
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
/// * [`t_wet_bulb_from_hum_ratio`] — inverse conversion.
/// * [`hum_ratio_from_t_dew_point`] — use dew point instead.
/// * [`calc_from_t_wet_bulb`] — full moist-air state.
/// * [`ip::hum_ratio_from_t_wet_bulb`] — f64 calculation.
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
    t_dry_bulb: f32,
    t_wet_bulb: f32,
    pressure: f32,
) -> Result<f32, Error> {
    ip::hum_ratio_from_t_wet_bulb(
        f64::from(t_dry_bulb),
        f64::from(t_wet_bulb),
        f64::from(pressure),
    )
    .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::hum_ratio_from_vap_pres`].
///
/// Tells you how many kg of water the air holds for each kg of dry air, when you know the vapour
/// pressure. Use it to move from a pressure view to a mass view.
///
/// # Usage
///
/// Convert vapour pressure to lb water/lb dry air; use [`hum_ratio_from_rel_hum`]
/// when relative humidity is known instead. `vap_pres` is nonnegative psi.
/// `pressure` is positive psi (tested 0.145 to 145) and must exceed `vap_pres`.
/// Do not mix Pa and psi. Results below 1e-7 are floored, including at zero vapour pressure.
/// Inputs widen to f64 and outputs round once to f32; the spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs on fixture rows. Use the f64 sibling for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] for negative vapour pressure or
///   nonpositive total pressure.
/// * [`crate::ErrorKind::InconsistentInputs`] if `vap_pres >= pressure`.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::hum_ratio_from_vap_pres;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let pressure = 14.696_f32; // Total pressure in psi.
///     let vap_pres = 0.01_f32; // Water-vapour pressure in psi.
///     let ratio = hum_ratio_from_vap_pres(vap_pres, pressure)?;
///     let expected = ricemath_psychro::ip::hum_ratio_from_vap_pres(f64::from(vap_pres), f64::from(pressure))?;
///     assert_eq!(ratio, expected as f32);
///     Ok(())
/// }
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
/// * [`vap_pres_from_hum_ratio`] — inverse conversion.
/// * [`hum_ratio_from_rel_hum`] — use relative humidity instead.
/// * [`ip::hum_ratio_from_vap_pres`] — f64 calculation.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#hum_ratio_from_vap_pres`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetHumRatioFromVapPres and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn hum_ratio_from_vap_pres(vap_pres: f32, pressure: f32) -> Result<f32, Error> {
    ip::hum_ratio_from_vap_pres(f64::from(vap_pres), f64::from(pressure))
        .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::moist_air_density`].
///
/// Tells you the mass of 1 m3 of moist air, water included. Use it to turn an air flow in volume
/// into a flow in mass.
///
/// # Usage
///
/// Find total moist-air mass per volume in lb/ft³; use [`dry_air_density`] for dry air.
/// `t_dry_bulb` is °F, strictly above -459.67 (tested -148 to 392).
/// `hum_ratio` is nonnegative lb water/lb dry air; `pressure` is positive psi
/// (tested 0.145 to 145). Humidity ratios below 1e-7 are raised to that floor.
/// Do not confuse density with the reciprocal of volume per mass of dry air.
/// Inputs widen to f64 and outputs round once to f32; the spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs on fixture rows. Use the f64 sibling for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] for negative humidity ratio, nonpositive
///   pressure, or temperature at or below absolute zero (-459.67 °F).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::moist_air_density;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let pressure = 14.696_f32; // Total pressure in psi.
///     let humidity = 0.01_f32;
///     let density = moist_air_density(59.0, humidity, pressure)?;
///     let expected = ricemath_psychro::ip::moist_air_density(59.0, f64::from(humidity), f64::from(pressure))?;
///     assert_eq!(density, expected as f32);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It builds on [`moist_air_volume`]. For dry air use [`dry_air_density`].
///
/// # See also
///
/// * [`dry_air_density`] — excludes moisture.
/// * [`moist_air_volume`] — volume per mass of dry air.
/// * [`ip::moist_air_density`] — f64 calculation.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#moist_air_density`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetMoistAirDensity and its docstring;
///   read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn moist_air_density(t_dry_bulb: f32, hum_ratio: f32, pressure: f32) -> Result<f32, Error> {
    ip::moist_air_density(
        f64::from(t_dry_bulb),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::moist_air_enthalpy`].
///
/// Tells you the heat content of moist air, for each kg of dry air in it. Use it to size heating,
/// cooling and drying.
///
/// # Usage
///
/// Find moist-air enthalpy in Btu/lb dry air; use [`dry_air_enthalpy`] for dry air.
/// `t_dry_bulb` is any finite °F (tested -148 to 392); `hum_ratio` is nonnegative
/// lb water/lb dry air, floored at 1e-7. Do not pass relative humidity as a mass ratio.
/// SI and IP enthalpy use different reference zeros. Large outputs can round to f32 infinity.
/// Inputs widen to f64 and outputs round once to f32; the spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs on fixture rows. Use the f64 sibling for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] for negative humidity ratio.
///
/// Rounding overflow returns `Ok` with signed infinity, not an error.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::moist_air_enthalpy;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let humidity = 0.01_f32;
///     let enthalpy = moist_air_enthalpy(59.0, humidity)?;
///     let expected = ricemath_psychro::ip::moist_air_enthalpy(59.0, f64::from(humidity))?;
///     assert_eq!(enthalpy, expected as f32);
///     Ok(())
/// }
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
/// * [`dry_air_enthalpy`] — excludes moisture.
/// * [`hum_ratio_from_enthalpy_and_t_dry_bulb`] — recover humidity ratio.
/// * [`t_dry_bulb_from_enthalpy_and_hum_ratio`] — recover dry bulb.
/// * [`ip::moist_air_enthalpy`] — f64 calculation.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#moist_air_enthalpy`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetMoistAirEnthalpy and its docstring;
///   read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn moist_air_enthalpy(t_dry_bulb: f32, hum_ratio: f32) -> Result<f32, Error> {
    ip::moist_air_enthalpy(f64::from(t_dry_bulb), f64::from(hum_ratio))
        .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::moist_air_volume`].
///
/// Tells you how much space moist air takes, for each kg of dry air in it. Use it to size fans
/// and ducts.
///
/// # Usage
///
/// Find specific volume in ft³/lb of dry air; use [`dry_air_volume`] for dry air.
/// `t_dry_bulb` is in °F, above absolute zero; the spec tests -148 to 392 °F.
/// `hum_ratio` is water per dry air in lb/lb, at least 0; `pressure` is positive psi.
/// Values of `hum_ratio` below 1e-7 are raised to that floor. Do not pass Pa as psi.
/// Inputs widen to f64 and results round once to f32. The spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs; use the f64 counterpart for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] for negative `hum_ratio`, nonpositive
///   `pressure`, temperature at/below absolute zero, or a nonfinite f64 calculation.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::moist_air_volume;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let volume = moist_air_volume(59.0, 0.01, 8.7)?;
///     let expected = ricemath_psychro::ip::moist_air_volume(59.0, f64::from(0.01_f32), f64::from(8.7_f32))?;
///     assert_eq!(volume, expected as f32);
///     Ok(())
/// }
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
/// * [`dry_air_volume`] — volume without moisture.
/// * [`moist_air_density`] — mass per unit volume.
/// * [`ip::moist_air_volume`] — f64 calculation.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#moist_air_volume`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetMoistAirVolume and its docstring;
///   read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn moist_air_volume(t_dry_bulb: f32, hum_ratio: f32, pressure: f32) -> Result<f32, Error> {
    ip::moist_air_volume(
        f64::from(t_dry_bulb),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::rel_hum_from_hum_ratio`].
///
/// Tells you the relative humidity when you know how much water the air holds by mass. Use it to
/// show a humidity that people know.
///
/// # Usage
///
/// Convert water per dry air to relative humidity as a fraction; use
/// [`rel_hum_from_t_dew_point`] when a dew-point measurement is available.
/// `t_dry_bulb` is -148 to 392 °F; `hum_ratio` is nonnegative lb/lb of dry air;
/// `pressure` is positive psi. Humidity ratios below 1e-7 are floored.
/// The result may exceed 1 for supersaturated inputs; it is not a percentage.
/// Inputs widen to f64 and results round once to f32. The spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs; use the f64 counterpart for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] for temperature outside -148 to 392 °F,
///   negative `hum_ratio`, nonpositive `pressure`, or a nonfinite f64 calculation.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::rel_hum_from_hum_ratio;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let humidity = rel_hum_from_hum_ratio(59.0, 0.01, 8.7)?;
///     let expected = ricemath_psychro::ip::rel_hum_from_hum_ratio(59.0, f64::from(0.01_f32), f64::from(8.7_f32))?;
///     assert_eq!(humidity, expected as f32);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It is the reverse of [`hum_ratio_from_rel_hum`]. It uses [`vap_pres_from_hum_ratio`] and
/// [`sat_vap_pres`]. The function [`vapor_pressure_deficit`] builds on it.
///
/// # See also
///
/// * [`hum_ratio_from_rel_hum`] — inverse conversion.
/// * [`rel_hum_from_t_dew_point`] — uses dew point.
/// * [`ip::rel_hum_from_hum_ratio`] — f64 calculation.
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
    t_dry_bulb: f32,
    hum_ratio: f32,
    pressure: f32,
) -> Result<f32, Error> {
    ip::rel_hum_from_hum_ratio(
        f64::from(t_dry_bulb),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::rel_hum_from_t_dew_point`].
///
/// Tells you the relative humidity when you know the air temperature and the dew point. Use it to
/// turn a dew-point reading into a humidity that people know.
///
/// # Usage
///
/// Use dry-bulb and dew-point measurements to get relative humidity as a fraction.
/// Both temperatures are in °F, from -148 to 392, with dew point no higher than dry bulb.
/// Use [`rel_hum_from_t_wet_bulb`] for a wet-bulb measurement instead.
/// Do not interchange dew point and wet bulb, or read the result as a percentage.
/// Inputs widen to f64 and results round once to f32. The spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs; use the f64 counterpart for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] if either temperature is outside -148 to 392 °F.
/// * [`crate::ErrorKind::InconsistentInputs`] if dew point exceeds dry bulb.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::rel_hum_from_t_dew_point;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let humidity = rel_hum_from_t_dew_point(59.0, 59.0)?;
///     assert_eq!(humidity, 1.0);
///     Ok(())
/// }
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
/// * [`t_dew_point_from_rel_hum`] — inverse conversion.
/// * [`rel_hum_from_t_wet_bulb`] — uses wet bulb.
/// * [`ip::rel_hum_from_t_dew_point`] — f64 calculation.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#rel_hum_from_t_dew_point`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetRelHumFromTDewPoint and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn rel_hum_from_t_dew_point(t_dry_bulb: f32, t_dew_point: f32) -> Result<f32, Error> {
    ip::rel_hum_from_t_dew_point(f64::from(t_dry_bulb), f64::from(t_dew_point))
        .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::rel_hum_from_t_wet_bulb`].
///
/// Tells you the relative humidity when you know the dry-bulb and wet-bulb temperatures and the
/// pressure. Use it with a wet-bulb thermometer.
///
/// # Usage
///
/// Use a psychrometer's dry-bulb and wet-bulb readings to get a humidity fraction.
/// Both temperatures are in °F, from -148 to 392; wet bulb must not exceed dry bulb.
/// `pressure` is positive psi and must exceed saturation pressure at the wet bulb.
/// Use [`rel_hum_from_t_dew_point`] for dew point instead. Not all temperature pairs
/// represent positive moisture: the intermediate humidity ratio is floored at 1e-7.
/// Inputs widen to f64 and results round once to f32. The spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs; use the f64 counterpart for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] for temperature outside -148 to 392 °F,
///   nonpositive `pressure`, a nonpositive wet-bulb equation denominator,
///   or a nonfinite f64 calculation.
/// * [`crate::ErrorKind::InconsistentInputs`] if wet bulb exceeds dry bulb,
///   or its saturation pressure is at least `pressure`.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::rel_hum_from_t_wet_bulb;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let humidity = rel_hum_from_t_wet_bulb(59.0, 59.0, 8.7)?;
///     assert!((humidity - 1.0).abs() <= 2.0 * f32::EPSILON);
///     Ok(())
/// }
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
/// * [`t_wet_bulb_from_rel_hum`] — inverse conversion.
/// * [`rel_hum_from_t_dew_point`] — uses dew point.
/// * [`ip::rel_hum_from_t_wet_bulb`] — f64 calculation.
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
    t_dry_bulb: f32,
    t_wet_bulb: f32,
    pressure: f32,
) -> Result<f32, Error> {
    ip::rel_hum_from_t_wet_bulb(
        f64::from(t_dry_bulb),
        f64::from(t_wet_bulb),
        f64::from(pressure),
    )
    .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::rel_hum_from_vap_pres`].
///
/// Tells you how full of water the air is, as a fraction, when you know the vapour pressure. Use
/// it to show a humidity that people know.
///
/// # Usage
///
/// Convert water-vapour partial pressure to relative humidity as a fraction.
/// `t_dry_bulb` is -148 to 392 °F; `vap_pres` is nonnegative psi, not total pressure.
/// Use [`rel_hum_from_hum_ratio`] when moisture is given as a mass ratio.
/// Zero vapour pressure gives zero humidity; supersaturation may give a result above 1.
/// Inputs widen to f64 and results round once to f32. The spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs; use the f64 counterpart for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] for temperature outside -148 to 392 °F,
///   negative `vap_pres`, or a nonfinite f64 calculation.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::rel_hum_from_vap_pres;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let humidity = rel_hum_from_vap_pres(59.0, 0.0)?;
///     assert_eq!(humidity, 0.0);
///     Ok(())
/// }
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
/// * [`vap_pres_from_rel_hum`] — inverse conversion.
/// * [`rel_hum_from_hum_ratio`] — uses a mass ratio.
/// * [`ip::rel_hum_from_vap_pres`] — f64 calculation.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#rel_hum_from_vap_pres`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetRelHumFromVapPres and its docstring;
///   read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn rel_hum_from_vap_pres(t_dry_bulb: f32, vap_pres: f32) -> Result<f32, Error> {
    ip::rel_hum_from_vap_pres(f64::from(t_dry_bulb), f64::from(vap_pres))
        .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::sat_air_enthalpy`].
///
/// Tells you the heat content of air that is full of water, at a given temperature and pressure.
/// Use it for cooling-coil and drying work.
///
/// # Usage
///
/// Find saturated-air enthalpy in Btu/lb of dry air; use [`moist_air_enthalpy`]
/// when the humidity ratio is known and air need not be saturated.
/// `t_dry_bulb` is -148 to 392 °F; `pressure` is positive psi and must exceed
/// [`sat_vap_pres`] at that temperature. The humidity ratio is floored at 1e-7.
/// Do not substitute SI enthalpy: its reference zero differs from IP enthalpy.
/// Inputs widen to f64 and results round once to f32. The spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs; use the f64 counterpart for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] for temperature outside -148 to 392 °F,
///   nonpositive `pressure`, or a nonfinite f64 calculation.
/// * [`crate::ErrorKind::InconsistentInputs`] if saturation pressure is at least `pressure`.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::sat_air_enthalpy;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let enthalpy = sat_air_enthalpy(59.0, 8.7)?;
///     let expected = ricemath_psychro::ip::sat_air_enthalpy(59.0, f64::from(8.7_f32))?;
///     assert_eq!(enthalpy, expected as f32);
///     Ok(())
/// }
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
/// * [`moist_air_enthalpy`] — enthalpy at a given humidity ratio.
/// * [`sat_hum_ratio`] — saturated moisture content.
/// * [`ip::sat_air_enthalpy`] — f64 calculation.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#sat_air_enthalpy`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetSatAirEnthalpy and its docstring;
///   read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn sat_air_enthalpy(t_dry_bulb: f32, pressure: f32) -> Result<f32, Error> {
    ip::sat_air_enthalpy(f64::from(t_dry_bulb), f64::from(pressure))
        .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::sat_hum_ratio`].
///
/// Tells you the most water that air can carry, in kg per kg of dry air, at a given temperature
/// and pressure. Use it to know when air is full.
///
/// # Usage
///
/// Find saturated water per dry air in lb/lb; use [`hum_ratio_from_rel_hum`]
/// for air at a specified relative humidity.
/// `t_dry_bulb` is -148 to 392 °F; `pressure` is positive psi and must exceed
/// [`sat_vap_pres`] at that temperature. Results below 1e-7 are floored.
/// This is a dry-air mass ratio, not specific humidity per mass of moist air.
/// Inputs widen to f64 and results round once to f32. The spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs; use the f64 counterpart for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] for temperature outside -148 to 392 °F,
///   nonpositive `pressure`, or a nonfinite f64 calculation.
/// * [`crate::ErrorKind::InconsistentInputs`] if saturation pressure is at least `pressure`.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::sat_hum_ratio;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let ratio = sat_hum_ratio(59.0, 8.7)?;
///     assert_eq!(ratio, ricemath_psychro::ip32::hum_ratio_from_rel_hum(59.0, 1.0, 8.7)?);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It chains [`sat_vap_pres`] and [`hum_ratio_from_vap_pres`]. [`degree_of_saturation`] divides a
/// humidity ratio by it. [`sat_air_enthalpy`] uses it.
///
/// # See also
///
/// * [`hum_ratio_from_rel_hum`] — allows unsaturated air.
/// * [`sat_air_enthalpy`] — saturated enthalpy.
/// * [`ip::sat_hum_ratio`] — f64 calculation.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#sat_hum_ratio`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetSatHumRatio and its docstring; read
///   directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn sat_hum_ratio(t_dry_bulb: f32, pressure: f32) -> Result<f32, Error> {
    ip::sat_hum_ratio(f64::from(t_dry_bulb), f64::from(pressure))
        .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::sat_vap_pres`].
///
/// Tells you the most water vapour that air can hold at a given temperature, written as a
/// pressure. Use it as the base of most humidity work.
///
/// # Usage
///
/// Find saturation vapour pressure in psi at `t_dry_bulb`, from -148 to 392 °F.
/// Use [`vap_pres_from_rel_hum`] for actual vapour pressure at a known humidity.
/// The ice/water formula switches at 32.018 °F; do not pass Celsius or expect Pa.
/// Inputs widen to f64 and results round once to f32. The spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs; use the f64 counterpart for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] if `t_dry_bulb` is outside -148 to 392 °F.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::sat_vap_pres;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let pressure = sat_vap_pres(59.0)?;
///     assert_eq!(pressure, ricemath_psychro::ip::sat_vap_pres(59.0)? as f32);
///     Ok(())
/// }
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
/// * [`vap_pres_from_rel_hum`] — actual vapour pressure.
/// * [`sat_hum_ratio`] — saturated mass ratio.
/// * [`ip::sat_vap_pres`] — f64 calculation.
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
pub fn sat_vap_pres(t_dry_bulb: f32) -> Result<f32, Error> {
    ip::sat_vap_pres(f64::from(t_dry_bulb)).map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::sea_level_pressure`].
///
/// Tells you what the pressure would be at sea level, when you know the pressure at your height.
/// Use it to compare readings from places at different heights.
///
/// # Usage
///
/// Reduce observed `station_pressure` (psi) to sea-level pressure (psi).
/// `altitude` is feet above sea level; `t_dry_bulb` is °F. No source ranges are stated;
/// tested ranges are 4.4–16 psi, -1000–30000 ft and -148–392 °F, respectively.
/// The mean air-column absolute temperature must be positive. Use [`station_pressure`]
/// for the inverse, or [`standard_atm_pressure`] for a standard-atmosphere estimate.
/// Do not pass metres as feet or confuse observed pressure with sea-level pressure.
/// Inputs widen to f64 and results round once to f32. The spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs; use the f64 counterpart for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] if the mean air-column temperature is at/below
///   absolute zero, or the f64 pressure calculation is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::sea_level_pressure;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let pressure = sea_level_pressure(8.7, 0.0, 59.0)?;
///     assert_eq!(pressure, 8.7);
///     Ok(())
/// }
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
/// * [`station_pressure`] — inverse altitude correction.
/// * [`standard_atm_pressure`] — standard-atmosphere estimate.
/// * [`ip::sea_level_pressure`] — f64 calculation.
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
    station_pressure: f32,
    altitude: f32,
    t_dry_bulb: f32,
) -> Result<f32, Error> {
    ip::sea_level_pressure(
        f64::from(station_pressure),
        f64::from(altitude),
        f64::from(t_dry_bulb),
    )
    .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::specific_hum_from_hum_ratio`].
///
/// Changes a humidity ratio into a specific humidity. The first counts water per kg of dry air.
/// The second counts water per kg of moist air.
///
/// # Usage
///
/// Convert water per dry air to water per moist air, both in lb/lb.
/// `hum_ratio` must be nonnegative; values below 1e-7 are raised to that floor.
/// Use [`hum_ratio_from_specific_hum`] to convert in the other direction.
/// Do not confuse either mass ratio with relative humidity; zero input is floored.
/// Inputs widen to f64 and results round once to f32. The spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs; use the f64 counterpart for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] if `hum_ratio` is negative.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::specific_hum_from_hum_ratio;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let humidity = specific_hum_from_hum_ratio(0.01)?;
///     let expected = ricemath_psychro::ip::specific_hum_from_hum_ratio(f64::from(0.01_f32))?;
///     assert_eq!(humidity, expected as f32);
///     Ok(())
/// }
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
/// * [`hum_ratio_from_specific_hum`] — inverse mass-ratio conversion.
/// * [`rel_hum_from_hum_ratio`] — relative humidity instead.
/// * [`ip::specific_hum_from_hum_ratio`] — f64 calculation.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#specific_hum_from_hum_ratio`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetSpecificHumFromHumRatio and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn specific_hum_from_hum_ratio(hum_ratio: f32) -> Result<f32, Error> {
    ip::specific_hum_from_hum_ratio(f64::from(hum_ratio)).map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::standard_atm_pressure`].
///
/// Tells you the air pressure of a standard atmosphere at a height above sea level. Use it when
/// you have no barometer reading.
///
/// # Usage
///
/// Estimate standard-atmosphere pressure in psi from `altitude` in feet above sea level.
/// The source states no altitude range; the spec tests -1000 to 30000 ft.
/// The power-law base must be nonnegative; zero base returns zero pressure.
/// Use [`station_pressure`] for a correction using actual sea-level pressure and temperature.
/// Do not treat this standard profile as an observed weather pressure.
/// Inputs widen to f64 and results round once to f32. The spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs; use the f64 counterpart for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] if the power-law base is negative,
///   or the f64 pressure calculation is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::standard_atm_pressure;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let pressure = standard_atm_pressure(0.0)?;
///     assert_eq!(pressure, ricemath_psychro::ip::standard_atm_pressure(0.0)? as f32);
///     Ok(())
/// }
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
/// * [`standard_atm_temperature`] — temperature of the same profile.
/// * [`station_pressure`] — uses observed sea-level pressure.
/// * [`ip::standard_atm_pressure`] — f64 calculation.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#standard_atm_pressure`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetStandardAtmPressure and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn standard_atm_pressure(altitude: f32) -> Result<f32, Error> {
    ip::standard_atm_pressure(f64::from(altitude)).map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::standard_atm_temperature`].
///
/// Tells you the air temperature of a standard atmosphere at a height above sea level. Use it as
/// a default when you have no measured temperature.
///
/// # Usage
///
/// Estimate standard-atmosphere temperature in °F from `altitude` in feet above sea level.
/// No source altitude range is stated; the spec tests -1000 to 30000 ft.
/// Use [`standard_atm_pressure`] for pressure on the same profile.
/// This is a standard profile, not a measured temperature; do not pass metres as feet.
/// Inputs widen to f64 and results round once to f32. The spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs; use the f64 counterpart for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] if the f64 temperature calculation is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::standard_atm_temperature;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let temperature = standard_atm_temperature(0.0)?;
///     assert_eq!(temperature, 59.0);
///     Ok(())
/// }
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
/// * [`standard_atm_pressure`] — pressure of the same profile.
/// * [`sea_level_pressure`] — uses a measured temperature.
/// * [`ip::standard_atm_temperature`] — f64 calculation.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#standard_atm_temperature`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetStandardAtmTemperature and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn standard_atm_temperature(altitude: f32) -> Result<f32, Error> {
    ip::standard_atm_temperature(f64::from(altitude)).map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::station_pressure`].
///
/// Tells you the pressure that a barometer shows at your height, when you know the sea-level
/// pressure of a weather report. It is the reverse of `sea_level_pressure`.
///
/// # Usage
///
/// Convert `sea_level_pressure` (psi) to observed station pressure (psi).
/// `altitude` is feet above sea level; `t_dry_bulb` is °F. No source ranges are stated;
/// tested ranges are 4.4–16 psi, -1000–30000 ft and -148–392 °F, respectively.
/// The mean air-column absolute temperature must be positive. Use [`sea_level_pressure`]
/// for the inverse, or [`standard_atm_pressure`] when only altitude is known.
/// Do not pass sea-level pressure directly to functions requiring local total pressure.
/// Inputs widen to f64 and results round once to f32. The spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs; use the f64 counterpart for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] if the mean air-column temperature is at/below
///   absolute zero, or the f64 pressure calculation is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::station_pressure;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let pressure = station_pressure(8.7, 0.0, 59.0)?;
///     assert_eq!(pressure, 8.7);
///     Ok(())
/// }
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
/// * [`sea_level_pressure`] — inverse altitude correction.
/// * [`standard_atm_pressure`] — standard-atmosphere estimate.
/// * [`ip::station_pressure`] — f64 calculation.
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
    sea_level_pressure: f32,
    altitude: f32,
    t_dry_bulb: f32,
) -> Result<f32, Error> {
    ip::station_pressure(
        f64::from(sea_level_pressure),
        f64::from(altitude),
        f64::from(t_dry_bulb),
    )
    .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::t_dew_point_from_hum_ratio`].
///
/// Tells you the dew point when you know how much water the air holds by mass. Use it when your
/// data is a humidity ratio.
///
/// # Usage
///
/// Find dew point in °F from `t_dry_bulb` (-148 to 392 °F), nonnegative
/// `hum_ratio` (lb water/lb dry air) and positive `pressure` (psi).
/// Use [`t_dew_point_from_rel_hum`] for a relative-humidity measurement instead.
/// Humidity ratios below 1e-7 are floored; the resulting vapour pressure must lie
/// between [`sat_vap_pres`] at -148 and 392 °F. Very dry inputs can still fail.
/// The result is capped at dry bulb; do not interpret that cap as a supersaturation check.
/// Inputs widen to f64 and results round once to f32. The spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs; use the f64 counterpart for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] for dry bulb outside -148 to 392 °F,
///   negative `hum_ratio`, nonpositive `pressure`, or derived vapour pressure
///   outside the saturation-pressure range at -148 to 392 °F.
/// * [`crate::ErrorKind::NoConvergence`] if dew-point iteration reaches its limit.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::t_dew_point_from_hum_ratio;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let dew_point = t_dew_point_from_hum_ratio(59.0, 0.01, 8.7)?;
///     let expected = ricemath_psychro::ip::t_dew_point_from_hum_ratio(59.0, f64::from(0.01_f32), f64::from(8.7_f32))?;
///     assert_eq!(dew_point, expected as f32);
///     Ok(())
/// }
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
/// * [`t_dew_point_from_rel_hum`] — uses a humidity fraction.
/// * [`hum_ratio_from_t_dew_point`] — inverse moisture conversion.
/// * [`ip::t_dew_point_from_hum_ratio`] — f64 calculation.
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
    t_dry_bulb: f32,
    hum_ratio: f32,
    pressure: f32,
) -> Result<f32, Error> {
    ip::t_dew_point_from_hum_ratio(
        f64::from(t_dry_bulb),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::t_dew_point_from_rel_hum`].
///
/// Tells you the temperature at which the air starts to drop water, when you know the temperature
/// and the relative humidity. Use it to check if a wall or a pipe will get wet.
///
/// # Usage
///
/// Find dew point in °F from `t_dry_bulb` (-148 to 392 °F) and `rel_hum` (0 to 1).
/// Use [`t_dew_point_from_hum_ratio`] when moisture is a mass ratio instead.
/// Pass humidity as a fraction, not a percentage. Zero humidity, and values whose
/// vapour pressure is below [`sat_vap_pres`] at -148 °F, have no dew point in range.
/// Inputs widen to f64 and results round once to f32. The spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs; use the f64 counterpart for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] for dry bulb outside -148 to 392 °F,
///   `rel_hum` outside 0 to 1, or humidity too low for a dew point at/above -148 °F
///   (including zero humidity).
/// * [`crate::ErrorKind::NoConvergence`] if dew-point iteration reaches its limit.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::t_dew_point_from_rel_hum;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let dew_point = t_dew_point_from_rel_hum(59.0, 1.0)?;
///     assert_eq!(dew_point, 59.0);
///     Ok(())
/// }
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
/// * [`rel_hum_from_t_dew_point`] — inverse humidity conversion.
/// * [`t_dew_point_from_hum_ratio`] — uses a mass ratio.
/// * [`ip::t_dew_point_from_rel_hum`] — f64 calculation.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#t_dew_point_from_rel_hum`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetTDewPointFromRelHum and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn t_dew_point_from_rel_hum(t_dry_bulb: f32, rel_hum: f32) -> Result<f32, Error> {
    ip::t_dew_point_from_rel_hum(f64::from(t_dry_bulb), f64::from(rel_hum))
        .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::t_dew_point_from_t_wet_bulb`].
///
/// Tells you the dew point when you know the dry-bulb and wet-bulb temperatures and the pressure.
/// Use it when you have a wet-bulb thermometer.
///
/// # Usage
///
/// Find dew point in degF from measured dry- and wet-bulb temperatures.
/// Use [`t_dew_point_from_rel_hum`] when relative humidity is known instead.
/// Both temperatures must be in -148..=392 degF, with wet bulb at most dry bulb.
/// `pressure` is total pressure in psi, strictly positive with no stated upper limit.
/// Do not pass Celsius or Pa. The intermediate humidity ratio is floored at 1e-7.
/// Computes in f64 and rounds once; use the f64 counterpart for tighter accuracy.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] for any NaN or infinite input.
/// * [`crate::ErrorKind::OutOfRange`] for temperatures outside the stated range,
///   pressure at or below zero, or derived vapour pressure outside the saturation
///   pressures at -148 and 392 degF.
/// * [`crate::ErrorKind::InconsistentInputs`] for wet bulb above dry bulb, or
///   saturation pressure at wet bulb at least total pressure.
/// * [`crate::ErrorKind::NoConvergence`] if the capped solver misses its tolerance.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::t_dew_point_from_t_wet_bulb;
///
/// let value = t_dew_point_from_t_wet_bulb(-76.0, -85.0, 8.7)?;
/// let expected = -130.03989117484102_f32;
/// // The f32 specification allows two units in the last place.
/// assert!(value.to_bits().abs_diff(expected.to_bits()) <= 2);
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
/// * [`t_dew_point_from_rel_hum`]: uses relative humidity.
/// * [`t_dew_point_from_vap_pres`]: uses vapour pressure.
/// * [`ip::t_dew_point_from_t_wet_bulb`]: returns f64.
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
    t_dry_bulb: f32,
    t_wet_bulb: f32,
    pressure: f32,
) -> Result<f32, Error> {
    ip::t_dew_point_from_t_wet_bulb(
        f64::from(t_dry_bulb),
        f64::from(t_wet_bulb),
        f64::from(pressure),
    )
    .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::t_dew_point_from_vap_pres`].
///
/// Tells you the dew point when you know the vapour pressure. Use it when your data is a pressure
/// of water vapour.
///
/// # Usage
///
/// Find dew point in degF from water-vapour partial pressure in psi.
/// Use [`t_dew_point_from_hum_ratio`] when a humidity ratio is known instead.
/// `t_dry_bulb` must be in -148..=392 degF; the result is capped at this dry bulb.
/// `vap_pres` must lie between saturation pressures at -148 and 392 degF,
/// approximately 2.037926e-7..=225.5442 psi; the exact computed endpoints apply.
/// Zero vapour pressure has no dew point in this range; do not pass Pa.
/// Computes in f64 and rounds once; use the f64 counterpart for tighter accuracy.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] for any NaN or infinite input.
/// * [`crate::ErrorKind::OutOfRange`] for dry bulb outside -148..=392 degF
///   or vapour pressure outside the saturation-pressure endpoints above.
/// * [`crate::ErrorKind::NoConvergence`] if the capped solver misses its tolerance.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::t_dew_point_from_vap_pres;
///
/// let value = t_dew_point_from_vap_pres(-76.0, 0.001)?;
/// let expected = -76.0_f32;
/// // The f32 specification allows two units in the last place.
/// assert!(value.to_bits().abs_diff(expected.to_bits()) <= 2);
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
/// * [`vap_pres_from_t_dew_point`]: converts dew point back to pressure.
/// * [`t_dew_point_from_rel_hum`]: uses relative humidity.
/// * [`ip::t_dew_point_from_vap_pres`]: returns f64.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#t_dew_point_from_vap_pres`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetTDewPointFromVapPres and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn t_dew_point_from_vap_pres(t_dry_bulb: f32, vap_pres: f32) -> Result<f32, Error> {
    ip::t_dew_point_from_vap_pres(f64::from(t_dry_bulb), f64::from(vap_pres))
        .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::t_dry_bulb_from_enthalpy_and_hum_ratio`].
///
/// Tells you the air temperature when you know the heat content and the humidity ratio. Use it to
/// undo a moist-air enthalpy calculation.
///
/// # Usage
///
/// Recover dry-bulb temperature in degF from enthalpy and humidity ratio.
/// Use [`t_dry_bulb_from_moist_air_volume_and_hum_ratio`] for volume data instead.
/// `enthalpy` is Btu/lb of dry air, with no stated range; `hum_ratio` is
/// lb water/lb dry air, nonnegative and floored at 1e-7.
/// Do not use SI enthalpy: the IP and SI enthalpy zero points differ.
/// Computes in f64 and rounds once; use the f64 counterpart for tighter accuracy.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] for any NaN or infinite input.
/// * [`crate::ErrorKind::OutOfRange`] for negative humidity ratio or
///   a non-finite f64 calculation result (reported against `enthalpy`).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::t_dry_bulb_from_enthalpy_and_hum_ratio;
///
/// let value = t_dry_bulb_from_enthalpy_and_hum_ratio(-5.0, 1e-05)?;
/// let expected = -20.87715543929104_f32;
/// // The f32 specification allows two units in the last place.
/// assert!(value.to_bits().abs_diff(expected.to_bits()) <= 2);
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
/// * [`moist_air_enthalpy`]: computes enthalpy from temperature.
/// * [`hum_ratio_from_enthalpy_and_t_dry_bulb`]: solves for humidity ratio.
/// * [`ip::t_dry_bulb_from_enthalpy_and_hum_ratio`]: returns f64.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#t_dry_bulb_from_enthalpy_and_hum_ratio`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetTDryBulbFromEnthalpyAndHumRatio and
///   its docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn t_dry_bulb_from_enthalpy_and_hum_ratio(enthalpy: f32, hum_ratio: f32) -> Result<f32, Error> {
    ip::t_dry_bulb_from_enthalpy_and_hum_ratio(f64::from(enthalpy), f64::from(hum_ratio))
        .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::t_dry_bulb_from_moist_air_volume_and_hum_ratio`].
///
/// Tells you the air temperature when you know the volume of the air and the humidity ratio. Use
/// it to undo a moist-air volume calculation.
///
/// # Usage
///
/// Recover dry-bulb temperature in degF from specific volume and humidity ratio.
/// Use [`t_dry_bulb_from_enthalpy_and_hum_ratio`] for enthalpy data instead.
/// `volume` is ft3/lb of dry air with no stated range; `hum_ratio` is nonnegative
/// lb water/lb dry air, floored at 1e-7. `pressure` is total psi, strictly positive
/// with no stated upper limit. Do not pass total volume or pressure in Pa.
/// Computes in f64 and rounds once; use the f64 counterpart for tighter accuracy.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] for any NaN or infinite input.
/// * [`crate::ErrorKind::OutOfRange`] for negative humidity ratio, pressure
///   at or below zero, or a non-finite f64 result (reported against `volume`).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::t_dry_bulb_from_moist_air_volume_and_hum_ratio;
///
/// let value = t_dry_bulb_from_moist_air_volume_and_hum_ratio(13.0, 1e-05, 8.7)?;
/// let expected = -154.40030661621384_f32;
/// // The f32 specification allows two units in the last place.
/// assert!(value.to_bits().abs_diff(expected.to_bits()) <= 2);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// It is the reverse of [`moist_air_volume`] for the temperature.
///
/// # See also
///
/// * [`moist_air_volume`]: computes specific volume from temperature.
/// * [`t_dry_bulb_from_enthalpy_and_hum_ratio`]: uses enthalpy.
/// * [`ip::t_dry_bulb_from_moist_air_volume_and_hum_ratio`]: returns f64.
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
    volume: f32,
    hum_ratio: f32,
    pressure: f32,
) -> Result<f32, Error> {
    ip::t_dry_bulb_from_moist_air_volume_and_hum_ratio(
        f64::from(volume),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::t_fahrenheit_from_t_rankine`].
///
/// Changes a temperature from degrees Rankine to degrees Fahrenheit. Use it to show an absolute
/// IP temperature in a common scale.
///
/// # Usage
///
/// Convert absolute Rankine temperature to Fahrenheit; use
/// [`t_rankine_from_t_fahrenheit`] for the reverse conversion.
/// `t_rankine` is in degR; any finite value is accepted, with no range check.
/// Do not pass Kelvin or apply the Celsius conversion factor.
/// Computes in f64 and rounds once; use the f64 counterpart for tighter accuracy.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] for any NaN or infinite input.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::t_fahrenheit_from_t_rankine;
///
/// let value = t_fahrenheit_from_t_rankine(0.0)?;
/// let expected = -459.67_f32;
/// // The f32 specification allows two units in the last place.
/// assert!(value.to_bits().abs_diff(expected.to_bits()) <= 2);
/// # Ok::<(), ricemath_psychro::Error>(())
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
/// * [`t_rankine_from_t_fahrenheit`]: converts Fahrenheit to Rankine.
/// * [`ip::t_fahrenheit_from_t_rankine`]: returns f64.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#t_fahrenheit_from_t_rankine`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetTFahrenheitFromTRankine and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn t_fahrenheit_from_t_rankine(t_rankine: f32) -> Result<f32, Error> {
    ip::t_fahrenheit_from_t_rankine(f64::from(t_rankine)).map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::t_rankine_from_t_fahrenheit`].
///
/// Changes a temperature from degrees Fahrenheit to degrees Rankine. Use it for work in
/// inch-pound (IP) units.
///
/// # Usage
///
/// Convert Fahrenheit temperature to absolute Rankine; use
/// [`t_fahrenheit_from_t_rankine`] for the reverse conversion.
/// `t_fahrenheit` is in degF; any finite value is accepted, with no range check.
/// Do not pass Celsius; negative Fahrenheit values are valid inputs.
/// Computes in f64 and rounds once; use the f64 counterpart for tighter accuracy.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] for any NaN or infinite input.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::t_rankine_from_t_fahrenheit;
///
/// let value = t_rankine_from_t_fahrenheit(0.0)?;
/// let expected = 459.67_f32;
/// // The f32 specification allows two units in the last place.
/// assert!(value.to_bits().abs_diff(expected.to_bits()) <= 2);
/// # Ok::<(), ricemath_psychro::Error>(())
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
/// * [`t_fahrenheit_from_t_rankine`]: converts Rankine to Fahrenheit.
/// * [`ip::t_rankine_from_t_fahrenheit`]: returns f64.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#t_rankine_from_t_fahrenheit`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetTRankineFromTFahrenheit and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn t_rankine_from_t_fahrenheit(t_fahrenheit: f32) -> Result<f32, Error> {
    ip::t_rankine_from_t_fahrenheit(f64::from(t_fahrenheit))
        .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::t_wet_bulb_from_hum_ratio`].
///
/// Tells you what a wet-bulb thermometer would show, when you know how much water the air holds
/// by mass. Use it when your data is a humidity ratio.
///
/// # Usage
///
/// Find wet-bulb temperature in degF from dry bulb and humidity ratio.
/// Use [`t_wet_bulb_from_rel_hum`] when relative humidity is known instead.
/// `t_dry_bulb` must be in -148..=392 degF; `hum_ratio` is nonnegative
/// lb water/lb dry air, floored at 1e-7. `pressure` is total psi, strictly positive
/// with no stated upper limit. Do not pass specific humidity or pressure in Pa.
/// The derived vapour pressure must be within the saturation-pressure endpoints.
/// Computes in f64 and rounds once; use the f64 counterpart for tighter accuracy.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] for any NaN or infinite input.
/// * [`crate::ErrorKind::OutOfRange`] for dry bulb outside -148..=392 degF,
///   negative humidity ratio, pressure at or below zero, or derived vapour
///   pressure outside saturation pressures at -148 and 392 degF.
/// * [`crate::ErrorKind::NoConvergence`] if the capped solver misses its tolerance.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::t_wet_bulb_from_hum_ratio;
///
/// let value = t_wet_bulb_from_hum_ratio(-76.0, 1e-05, 8.7)?;
/// let expected = -76.00618001580878_f32;
/// // The f32 specification allows two units in the last place.
/// assert!(value.to_bits().abs_diff(expected.to_bits()) <= 2);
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
/// * [`t_wet_bulb_from_rel_hum`]: uses relative humidity.
/// * [`hum_ratio_from_t_wet_bulb`]: converts wet bulb back to humidity ratio.
/// * [`ip::t_wet_bulb_from_hum_ratio`]: returns f64.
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
    t_dry_bulb: f32,
    hum_ratio: f32,
    pressure: f32,
) -> Result<f32, Error> {
    ip::t_wet_bulb_from_hum_ratio(
        f64::from(t_dry_bulb),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::t_wet_bulb_from_rel_hum`].
///
/// Tells you what a wet-bulb thermometer would show, when you know the temperature, the relative
/// humidity and the pressure. Use it for cooling and heat-stress work.
///
/// # Usage
///
/// Find wet-bulb temperature in degF from dry bulb and relative humidity.
/// Use [`t_wet_bulb_from_t_dew_point`] when dew point is known instead.
/// `t_dry_bulb` must be in -148..=392 degF; `rel_hum` is a fraction in 0..=1,
/// not a percentage. `pressure` is total psi, strictly positive with no stated
/// upper limit. The derived humidity ratio is floored at 1e-7; zero relative
/// humidity can still fail if the derived dew point is outside the model range.
/// Computes in f64 and rounds once; use the f64 counterpart for tighter accuracy.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] for any NaN or infinite input.
/// * [`crate::ErrorKind::OutOfRange`] for dry bulb or relative humidity outside
///   the stated ranges, pressure at or below zero, or derived vapour pressure
///   outside saturation pressures at -148 and 392 degF after flooring.
/// * [`crate::ErrorKind::InconsistentInputs`] if relative humidity times
///   saturation pressure at dry bulb is at least total pressure.
/// * [`crate::ErrorKind::NoConvergence`] if the capped solver misses its tolerance.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::t_wet_bulb_from_rel_hum;
///
/// let value = t_wet_bulb_from_rel_hum(-76.0, 0.05, 8.7)?;
/// let expected = -76.0540653228429_f32;
/// // The f32 specification allows two units in the last place.
/// assert!(value.to_bits().abs_diff(expected.to_bits()) <= 2);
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
/// * [`t_wet_bulb_from_hum_ratio`]: uses humidity ratio.
/// * [`rel_hum_from_t_wet_bulb`]: converts wet bulb back to relative humidity.
/// * [`ip::t_wet_bulb_from_rel_hum`]: returns f64.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#t_wet_bulb_from_rel_hum`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetTWetBulbFromRelHum and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn t_wet_bulb_from_rel_hum(t_dry_bulb: f32, rel_hum: f32, pressure: f32) -> Result<f32, Error> {
    ip::t_wet_bulb_from_rel_hum(
        f64::from(t_dry_bulb),
        f64::from(rel_hum),
        f64::from(pressure),
    )
    .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::t_wet_bulb_from_t_dew_point`].
///
/// Tells you what a wet-bulb thermometer would show, when you know the dew point. Use it when a
/// dew-point sensor is your source.
///
/// # Usage
///
/// Find wet-bulb temperature in degF from dry bulb and dew point.
/// Use [`t_wet_bulb_from_rel_hum`] when relative humidity is known instead.
/// Both temperatures must be in -148..=392 degF, with dew point at most dry bulb.
/// `pressure` is total psi, strictly positive with no stated upper limit.
/// Do not pass Celsius or Pa; the derived humidity ratio is floored at 1e-7.
/// Computes in f64 and rounds once; use the f64 counterpart for tighter accuracy.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] for any NaN or infinite input.
/// * [`crate::ErrorKind::OutOfRange`] for temperatures outside the stated range,
///   pressure at or below zero, or derived vapour pressure outside saturation
///   pressures at -148 and 392 degF after flooring.
/// * [`crate::ErrorKind::InconsistentInputs`] for dew point above dry bulb,
///   or saturation pressure at dew point at least total pressure.
/// * [`crate::ErrorKind::NoConvergence`] if the capped solver misses its tolerance.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::t_wet_bulb_from_t_dew_point;
///
/// let value = t_wet_bulb_from_t_dew_point(-76.0, -94.0, 8.7)?;
/// let expected = -76.04313960610942_f32;
/// // The f32 specification allows two units in the last place.
/// assert!(value.to_bits().abs_diff(expected.to_bits()) <= 2);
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
/// * [`t_dew_point_from_t_wet_bulb`]: converts wet bulb back to dew point.
/// * [`t_wet_bulb_from_hum_ratio`]: uses humidity ratio.
/// * [`ip::t_wet_bulb_from_t_dew_point`]: returns f64.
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
    t_dry_bulb: f32,
    t_dew_point: f32,
    pressure: f32,
) -> Result<f32, Error> {
    ip::t_wet_bulb_from_t_dew_point(
        f64::from(t_dry_bulb),
        f64::from(t_dew_point),
        f64::from(pressure),
    )
    .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::vap_pres_from_hum_ratio`].
///
/// Tells you the vapour pressure of the air when you know the humidity ratio and the air
/// pressure. Use it to move from a mass view to a pressure view of the water.
///
/// # Usage
///
/// Find water-vapour partial pressure in psi from humidity ratio.
/// Use [`vap_pres_from_rel_hum`] for relative-humidity measurements instead.
/// `hum_ratio` is nonnegative lb water/lb dry air, floored at 1e-7;
/// `pressure` is total psi, strictly positive with no stated upper limit.
/// Do not pass specific humidity or pressure in Pa. A zero humidity ratio
/// is floored, so it does not give zero vapour pressure.
/// Computes in f64 and rounds once; use the f64 counterpart for tighter accuracy.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] for any NaN or infinite input.
/// * [`crate::ErrorKind::OutOfRange`] for negative humidity ratio or pressure
///   at or below zero.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::vap_pres_from_hum_ratio;
///
/// let value = vap_pres_from_hum_ratio(1e-05, 8.7)?;
/// let expected = 0.00013988150268106212_f32;
/// // The f32 specification allows two units in the last place.
/// assert!(value.to_bits().abs_diff(expected.to_bits()) <= 2);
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
/// * [`hum_ratio_from_vap_pres`]: converts pressure back to humidity ratio.
/// * [`vap_pres_from_t_dew_point`]: uses dew point.
/// * [`ip::vap_pres_from_hum_ratio`]: returns f64.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#vap_pres_from_hum_ratio`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetVapPresFromHumRatio and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn vap_pres_from_hum_ratio(hum_ratio: f32, pressure: f32) -> Result<f32, Error> {
    ip::vap_pres_from_hum_ratio(f64::from(hum_ratio), f64::from(pressure))
        .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::vap_pres_from_rel_hum`].
///
/// Tells you how much water vapour the air holds, as a pressure, when you know the temperature
/// and the relative humidity. Use it when a sensor gives relative humidity.
///
/// # Usage
///
/// Find water-vapour partial pressure in psi from dry bulb and relative humidity.
/// Use [`vap_pres_from_t_dew_point`] when dew point is known instead.
/// `t_dry_bulb` must be in -148..=392 degF; `rel_hum` is a fraction in 0..=1,
/// not a percentage. Zero relative humidity gives zero vapour pressure.
/// Do not pass Celsius; saturation pressure changes branches at 32.018 degF.
/// Computes in f64 and rounds once; use the f64 counterpart for tighter accuracy.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] for any NaN or infinite input.
/// * [`crate::ErrorKind::OutOfRange`] for dry bulb outside -148..=392 degF
///   or relative humidity outside 0..=1.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::vap_pres_from_rel_hum;
///
/// let value = vap_pres_from_rel_hum(-76.0, 0.05)?;
/// let expected = 7.844163704227308e-06_f32;
/// // The f32 specification allows two units in the last place.
/// assert!(value.to_bits().abs_diff(expected.to_bits()) <= 2);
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
/// * [`rel_hum_from_vap_pres`]: converts pressure back to relative humidity.
/// * [`vap_pres_from_hum_ratio`]: uses humidity ratio and total pressure.
/// * [`ip::vap_pres_from_rel_hum`]: returns f64.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#vap_pres_from_rel_hum`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetVapPresFromRelHum and its docstring;
///   read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn vap_pres_from_rel_hum(t_dry_bulb: f32, rel_hum: f32) -> Result<f32, Error> {
    ip::vap_pres_from_rel_hum(f64::from(t_dry_bulb), f64::from(rel_hum))
        .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::vap_pres_from_t_dew_point`].
///
/// Tells you how much water vapour the air holds when you know its dew point. Use it when a
/// dew-point sensor is your source.
///
/// # Usage
///
/// Find water-vapour partial pressure in psi from dew point.
/// Use [`vap_pres_from_rel_hum`] when dry bulb and relative humidity are known.
/// `t_dew_point` must be in -148..=392 degF; do not pass Celsius.
/// The saturation equation switches from ice to liquid water at 32.018 degF;
/// a below-freezing input uses saturation over ice.
/// Computes in f64 and rounds once; use the f64 counterpart for tighter accuracy.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] for any NaN or infinite input.
/// * [`crate::ErrorKind::OutOfRange`] for dew point outside -148..=392 degF.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::vap_pres_from_t_dew_point;
///
/// let value = vap_pres_from_t_dew_point(-94.0)?;
/// let expected = 3.7970118171534695e-05_f32;
/// // The f32 specification allows two units in the last place.
/// assert!(value.to_bits().abs_diff(expected.to_bits()) <= 2);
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
/// * [`t_dew_point_from_vap_pres`]: converts pressure back to dew point.
/// * [`sat_vap_pres`]: evaluates saturation pressure at a temperature.
/// * [`ip::vap_pres_from_t_dew_point`]: returns f64.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#vap_pres_from_t_dew_point`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetVapPresFromTDewPoint and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn vap_pres_from_t_dew_point(t_dew_point: f32) -> Result<f32, Error> {
    ip::vap_pres_from_t_dew_point(f64::from(t_dew_point)).map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`ip::vapor_pressure_deficit`].
///
/// Tells you how much more water vapour the air could still take. Use it for plants, drying and
/// other work where dryness of the air matters.
///
/// # Usage
///
/// Find saturation pressure minus actual vapour pressure, in psi.
/// Use [`vap_pres_from_hum_ratio`] when actual partial pressure is needed instead.
/// `t_dry_bulb` must be in -148..=392 degF; `hum_ratio` is nonnegative
/// lb water/lb dry air, floored at 1e-7. `pressure` is total psi, strictly positive
/// with no stated upper limit. Do not pass Pa or specific humidity.
/// Supersaturated inputs can return a negative deficit; it is not clamped to zero.
/// Computes in f64 and rounds once; use the f64 counterpart for tighter accuracy.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] for any NaN or infinite input.
/// * [`crate::ErrorKind::OutOfRange`] for dry bulb outside -148..=392 degF,
///   negative humidity ratio, pressure at or below zero, or a non-finite f64
///   intermediate or result (reported against `pressure`).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::vapor_pressure_deficit;
///
/// let hum_ratio = 1e-05_f32;
/// let pressure = 8.7_f32;
/// let value = vapor_pressure_deficit(-76.0, hum_ratio, pressure)?;
/// // Compare the exact rounding contract on the same representable inputs.
/// let expected = ricemath_psychro::ip::vapor_pressure_deficit(
///     -76.0, f64::from(hum_ratio), f64::from(pressure),
/// )? as f32;
/// assert_eq!(value, expected);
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
/// * [`vap_pres_from_hum_ratio`]: returns actual partial pressure.
/// * [`sat_vap_pres`]: returns saturation pressure.
/// * [`ip::vapor_pressure_deficit`]: returns f64.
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
    t_dry_bulb: f32,
    hum_ratio: f32,
    pressure: f32,
) -> Result<f32, Error> {
    ip::vapor_pressure_deficit(
        f64::from(t_dry_bulb),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(crate::single_precision::round_to_f32)
}

// ---- numbers with an uncertainty (the `_u` and `_propagate` forms) ------------------------------
crate::uncertain::define_u_functions!(f32, crate::system::IP, "ip32");
crate::uncertain::scalar_u!(
    f32,
    crate::system::IP,
    "ip32",
    t_fahrenheit_from_t_rankine,
    t_fahrenheit_from_t_rankine_u,
    t_fahrenheit_from_t_rankine_propagate,
    [t_rankine]
);
crate::uncertain::scalar_u!(
    f32,
    crate::system::IP,
    "ip32",
    t_rankine_from_t_fahrenheit,
    t_rankine_from_t_fahrenheit_u,
    t_rankine_from_t_fahrenheit_propagate,
    [t_fahrenheit]
);
