//! Single-precision SI API, with the units and domains of [`crate::si`].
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

use crate::{Error, MoistAir32, si};

/// Single-precision version of [`si::calc_from_rel_hum`].
///
/// Gives you the whole moist-air state in one call, when you know the temperature, the relative
/// humidity and the pressure. Use it when you need many properties at once.
///
/// # Usage
///
/// Use for a complete air state; use [`hum_ratio_from_rel_hum`] for only kg/kg.
/// `t_dry_bulb` is -100..=200 degC, `rel_hum` is 0..=1, and `pressure` is positive Pa.
/// Pass relative humidity as a fraction, not a percentage. Humidity ratios below 1e-7
/// kg/kg are floored; very dry states can still fall outside the dew-point domain.
/// Computed in f64 and rounded once; use the f64 sibling for tighter accuracy than the
/// specification’s two-ULP f32 allowance on fixture rows.
///
/// # Errors
///
/// * [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite) for any NaN or infinite input.
/// * `OutOfRange` for temperatures outside -100..=200 degC, RH outside 0..=1,
///   nonpositive pressure, or derived vapour pressure outside the dew-point domain.
/// * `InconsistentInputs` when derived vapour pressure or saturation pressure is at least total pressure.
/// * `NoConvergence` if a dew-point or wet-bulb solver reaches its iteration cap.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si32::calc_from_rel_hum;
///
/// let state = calc_from_rel_hum(25.0, 0.5, 101_325.0)?;
/// assert_eq!(state.rel_hum, 0.5);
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
/// * [`calc_from_t_dew_point`]: state from a measured dew point.
/// * [`calc_from_t_wet_bulb`]: state from a measured wet bulb.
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
    si::calc_from_rel_hum(
        f64::from(t_dry_bulb),
        f64::from(rel_hum),
        f64::from(pressure),
    )
    .map(MoistAir32::from)
}

/// Single-precision version of [`si::calc_from_t_dew_point`].
///
/// Gives you the whole moist-air state in one call, when you know the temperature, the dew point
/// and the pressure. Use it when you need many properties at once.
///
/// # Usage
///
/// Use for a complete state from a measured dew point; use [`hum_ratio_from_t_dew_point`]
/// for only kg/kg. Both temperatures are -100..=200 degC; `pressure` is positive Pa.
/// The dew point must not exceed the dry bulb. Do not supply kelvin or kPa.
/// Humidity ratios below 1e-7 kg/kg are floored.
/// Computed in f64 and rounded once; use the f64 sibling for tighter accuracy than the
/// specification’s two-ULP f32 allowance on fixture rows.
///
/// # Errors
///
/// * [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite) for any NaN or infinite input.
/// * `OutOfRange` for temperatures outside -100..=200 degC, nonpositive pressure,
///   or derived vapour pressure outside the dew-point solver domain.
/// * `InconsistentInputs` for dew point above dry bulb, or derived vapour pressure
///   or saturation pressure at least total pressure.
/// * `NoConvergence` if a dew-point or wet-bulb solver reaches its iteration cap.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si32::calc_from_t_dew_point;
///
/// let state = calc_from_t_dew_point(25.0, 10.0, 101_325.0)?;
/// assert_eq!(state.t_dew_point, 10.0);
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
/// * [`calc_from_rel_hum`]: state from relative humidity.
/// * [`calc_from_t_wet_bulb`]: state from wet bulb.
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
    si::calc_from_t_dew_point(
        f64::from(t_dry_bulb),
        f64::from(t_dew_point),
        f64::from(pressure),
    )
    .map(MoistAir32::from)
}

/// Single-precision version of [`si::calc_from_t_wet_bulb`].
///
/// Gives you the whole moist-air state in one call, when you know the dry-bulb and wet-bulb
/// temperatures and the pressure. Use it when you need many properties at once.
///
/// # Usage
///
/// Use for a complete state from a measured wet bulb; use [`hum_ratio_from_t_wet_bulb`]
/// for only kg/kg. Both temperatures are -100..=200 degC; `pressure` is positive Pa.
/// The wet bulb must not exceed the dry bulb. Do not supply kelvin or kPa.
/// Humidity ratios below 1e-7 kg/kg are floored; the derived dew point must be in range.
/// Computed in f64 and rounded once; use the f64 sibling for tighter accuracy than the
/// specification’s two-ULP f32 allowance on fixture rows.
///
/// # Errors
///
/// * [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite) for any NaN or infinite input.
/// * `OutOfRange` for temperatures outside -100..=200 degC, nonpositive pressure,
///   a nonpositive wet-bulb equation denominator, or derived vapour pressure outside
///   the dew-point domain.
/// * `InconsistentInputs` for wet bulb above dry bulb, or saturation pressure at the
///   wet bulb or dry bulb at least total pressure.
/// * `NoConvergence` if the dew-point solver reaches its iteration cap.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si32::calc_from_t_wet_bulb;
///
/// let state = calc_from_t_wet_bulb(25.0, 17.0, 101_325.0)?;
/// assert_eq!(state.t_wet_bulb, 17.0);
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
/// * [`calc_from_rel_hum`]: state from relative humidity.
/// * [`calc_from_t_dew_point`]: state from dew point.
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
    si::calc_from_t_wet_bulb(
        f64::from(t_dry_bulb),
        f64::from(t_wet_bulb),
        f64::from(pressure),
    )
    .map(MoistAir32::from)
}

/// Single-precision version of [`si::degree_of_saturation`].
///
/// Tells you how full of water the air is, compared with full air at the same temperature and
/// pressure. The answer is 0 for dry air and 1 for full air.
///
/// # Usage
///
/// Use for humidity ratio divided by its saturated value; use [`rel_hum_from_hum_ratio`]
/// for relative humidity instead. `t_dry_bulb` is -100..=200 degC, `hum_ratio` is
/// nonnegative kg water/kg dry air, and `pressure` is positive Pa, above saturation pressure.
/// Ratios below 1e-7 kg/kg are floored. Degree of saturation is not relative humidity.
/// Computed in f64 and rounded once; use the f64 sibling for tighter accuracy than the
/// specification’s two-ULP f32 allowance on fixture rows.
///
/// # Errors
///
/// * [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite) for any NaN or infinite input.
/// * `OutOfRange` for temperature outside -100..=200 degC, negative humidity ratio,
///   or nonpositive pressure.
/// * `InconsistentInputs` when saturation pressure is at least total pressure.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si32::degree_of_saturation;
///
/// let degree_of_saturation = degree_of_saturation(-60.0, 1e-05, 60000.0)?;
/// let expected = 0.8918573258876672_f32;
/// let ulp = f32::from_bits(expected.abs().to_bits() + 1) - expected.abs();
/// assert!((degree_of_saturation - expected).abs() <= 2.0 * ulp);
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
/// * [`sat_hum_ratio`]: saturated humidity ratio.
/// * [`rel_hum_from_hum_ratio`]: vapour-pressure ratio instead of mass-ratio fraction.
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
    si::degree_of_saturation(
        f64::from(t_dry_bulb),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::dry_air_density`].
///
/// Tells you the mass of 1 m3 of dry air, at a temperature and a pressure. Use it to turn an air
/// flow in volume into a flow in mass.
///
/// # Usage
///
/// Use for dry-air density in kg/m3; use [`moist_air_density`] when water is present.
/// `t_dry_bulb` is degC above absolute zero (-273.15 degC); `pressure` is positive Pa.
/// The spec tests -100..=200 degC and 1000..=1000000 Pa, not additional domain limits.
/// Do not supply kelvin or kPa.
/// Computed in f64 and rounded once; use the f64 sibling for tighter accuracy than the
/// specification’s two-ULP f32 allowance on fixture rows.
///
/// # Errors
///
/// * [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite) for any NaN or infinite input.
/// * `OutOfRange` for temperature at or below absolute zero or nonpositive pressure.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si32::dry_air_density;
///
/// let dry_air_density = dry_air_density(-60.0, 60000.0)?;
/// let expected = 0.9806645268207115_f32;
/// let ulp = f32::from_bits(expected.abs().to_bits() + 1) - expected.abs();
/// assert!((dry_air_density - expected).abs() <= 2.0 * ulp);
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
/// * [`dry_air_volume`]: reciprocal specific volume.
/// * [`moist_air_density`]: includes water mass.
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
    si::dry_air_density(f64::from(t_dry_bulb), f64::from(pressure))
        .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::dry_air_enthalpy`].
///
/// Tells you the heat content of 1 kg of dry air at a temperature. Use it to size heating or
/// cooling.
///
/// # Usage
///
/// Use for dry-air enthalpy in J/kg; use [`moist_air_enthalpy`] when water is present.
/// `t_dry_bulb` is finite degC; the spec states no range and tests -100..=200 degC.
/// Do not supply kelvin or read the result as kJ/kg. Negative enthalpy is valid.
/// Computed in f64 and rounded once; use the f64 sibling for tighter accuracy than the
/// specification’s two-ULP f32 allowance on fixture rows.
///
/// # Errors
///
/// * [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite) for any NaN or infinite input.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si32::dry_air_enthalpy;
///
/// let enthalpy = dry_air_enthalpy(25.0)?;
/// assert_eq!(enthalpy, 25_150.0);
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
/// * [`moist_air_enthalpy`]: includes water vapour.
/// * [`si::dry_air_enthalpy`]: f64 result.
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
    si::dry_air_enthalpy(f64::from(t_dry_bulb)).map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::dry_air_volume`].
///
/// Tells you how much space 1 kg of dry air takes, at a temperature and a pressure. Use it to
/// size fans and ducts.
///
/// # Usage
///
/// Use for dry-air specific volume in m3/kg; use [`moist_air_volume`] for humid air.
/// `t_dry_bulb` is degC above absolute zero (-273.15 degC); `pressure` is positive Pa.
/// The spec tests -100..=200 degC and 1000..=1000000 Pa, not additional domain limits.
/// Do not confuse specific volume with total volume or supply pressure in kPa.
/// Computed in f64 and rounded once; use the f64 sibling for tighter accuracy than the
/// specification’s two-ULP f32 allowance on fixture rows.
///
/// # Errors
///
/// * [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite) for any NaN or infinite input.
/// * `OutOfRange` for temperature at or below absolute zero or nonpositive pressure.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si32::dry_air_volume;
///
/// let dry_air_volume = dry_air_volume(-60.0, 60000.0)?;
/// let expected = 1.019716705_f32;
/// let ulp = f32::from_bits(expected.abs().to_bits() + 1) - expected.abs();
/// assert!((dry_air_volume - expected).abs() <= 2.0 * ulp);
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
/// * [`dry_air_density`]: reciprocal density.
/// * [`moist_air_volume`]: includes water vapour.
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
    si::dry_air_volume(f64::from(t_dry_bulb), f64::from(pressure))
        .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::hum_ratio_from_enthalpy_and_t_dry_bulb`].
///
/// Tells you the humidity ratio when you know the heat content and the air temperature. Use it to
/// undo a moist-air enthalpy calculation.
///
/// # Usage
///
/// Use to recover kg water/kg dry air from `enthalpy` in J/kg dry air and `t_dry_bulb`
/// in degC; use [`hum_ratio_from_rel_hum`] when relative humidity is known instead.
/// No source ranges are stated; tested ranges are -60000..=2400000 J/kg and -100..=200 degC.
/// The enthalpy equation denominator must be positive. Results below 1e-7 kg/kg are
/// floored, including negative computed ratios. Do not pass kJ/kg.
/// Computed in f64 and rounded once; use the f64 sibling for tighter accuracy than the
/// specification’s two-ULP f32 allowance on fixture rows.
///
/// # Errors
///
/// * [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite) for any NaN or infinite input.
/// * `OutOfRange` for `t_dry_bulb` making the enthalpy equation denominator nonpositive.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si32::hum_ratio_from_enthalpy_and_t_dry_bulb;
///
/// let ratio = hum_ratio_from_enthalpy_and_t_dry_bulb(25_150.0, 25.0)?;
/// assert_eq!(ratio, 1e-7); // The dry-air result is raised to the humidity-ratio floor.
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
/// * [`moist_air_enthalpy`]: forward calculation.
/// * [`t_dry_bulb_from_enthalpy_and_hum_ratio`]: solves for temperature instead.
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
    si::hum_ratio_from_enthalpy_and_t_dry_bulb(f64::from(enthalpy), f64::from(t_dry_bulb))
        .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::hum_ratio_from_rel_hum`].
///
/// Tells you how many kg of water the air holds for each kg of dry air, when you know the
/// temperature, the relative humidity and the pressure. Use it when a sensor gives relative
/// humidity.
///
/// # Usage
///
/// Use to get kg water/kg dry air from relative humidity; use [`calc_from_rel_hum`]
/// for a complete state. `t_dry_bulb` is -100..=200 degC, `rel_hum` is 0..=1,
/// and `pressure` is positive Pa, greater than the derived vapour pressure.
/// Pass RH as a fraction, not a percentage. Results below 1e-7 kg/kg are floored.
/// Computed in f64 and rounded once; use the f64 sibling for tighter accuracy than the
/// specification’s two-ULP f32 allowance on fixture rows.
///
/// # Errors
///
/// * [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite) for any NaN or infinite input.
/// * `OutOfRange` for temperature outside -100..=200 degC, RH outside 0..=1,
///   or nonpositive pressure.
/// * `InconsistentInputs` when derived vapour pressure is at least total pressure.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si32::hum_ratio_from_rel_hum;
///
/// let hum_ratio = hum_ratio_from_rel_hum(-60.0, 0.05, 60000.0)?;
/// let expected = 5.606181866014698e-07_f32;
/// let ulp = f32::from_bits(expected.abs().to_bits() + 1) - expected.abs();
/// assert!((hum_ratio - expected).abs() <= 2.0 * ulp);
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
/// * [`rel_hum_from_hum_ratio`]: inverse conversion.
/// * [`hum_ratio_from_t_dew_point`]: uses dew point instead.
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
    si::hum_ratio_from_rel_hum(
        f64::from(t_dry_bulb),
        f64::from(rel_hum),
        f64::from(pressure),
    )
    .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::hum_ratio_from_specific_hum`].
///
/// Changes a specific humidity into a humidity ratio. Use it when your data counts water per kg
/// of moist air.
///
/// # Usage
///
/// Use to convert `specific_hum` in kg water/kg moist air, in 0..1 (excluding 1),
/// to kg water/kg dry air; use [`specific_hum_from_hum_ratio`] for the inverse.
/// These mass bases differ: do not substitute relative humidity or humidity ratio.
/// Results below 1e-7 kg/kg are floored, including a zero input.
/// Computed in f64 and rounded once; use the f64 sibling for tighter accuracy than the
/// specification’s two-ULP f32 allowance on fixture rows.
///
/// # Errors
///
/// * [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite) for any NaN or infinite input.
/// * `OutOfRange` for `specific_hum` below 0 or at least 1.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si32::hum_ratio_from_specific_hum;
///
/// let ratio = hum_ratio_from_specific_hum(0.01)?;
/// assert_eq!(ratio, (f64::from(0.01_f32) / (1.0 - f64::from(0.01_f32))) as f32);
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
/// * [`specific_hum_from_hum_ratio`]: inverse mass-basis conversion.
/// * [`hum_ratio_from_rel_hum`]: uses relative humidity instead.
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
    si::hum_ratio_from_specific_hum(f64::from(specific_hum))
        .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::hum_ratio_from_t_dew_point`].
///
/// Tells you the humidity ratio of the air when you know its dew point and the pressure. Use it
/// when a dew-point sensor is your source.
///
/// # Usage
///
/// Use for kg water/kg dry air from `t_dew_point` in -100..=200 degC and positive
/// `pressure` in Pa, greater than saturation pressure at the dew point.
/// Use [`calc_from_t_dew_point`] when dry bulb and the complete state are needed.
/// Do not substitute wet bulb for dew point. Results below 1e-7 kg/kg are floored.
/// Computed in f64 and rounded once; use the f64 sibling for tighter accuracy than the
/// specification’s two-ULP f32 allowance on fixture rows.
///
/// # Errors
///
/// * [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite) for any NaN or infinite input.
/// * `OutOfRange` for dew point outside -100..=200 degC or nonpositive pressure.
/// * `InconsistentInputs` when saturation pressure at the dew point is at least total pressure.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si32::hum_ratio_from_t_dew_point;
///
/// let hum_ratio = hum_ratio_from_t_dew_point(-70.0, 60000.0)?;
/// let expected = 2.713713576726321e-06_f32;
/// let ulp = f32::from_bits(expected.abs().to_bits() + 1) - expected.abs();
/// assert!((hum_ratio - expected).abs() <= 2.0 * ulp);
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
/// * [`t_dew_point_from_hum_ratio`]: inverse with a dry-bulb limit.
/// * [`hum_ratio_from_t_wet_bulb`]: uses wet bulb instead.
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
    si::hum_ratio_from_t_dew_point(f64::from(t_dew_point), f64::from(pressure))
        .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::hum_ratio_from_t_wet_bulb`].
///
/// Tells you the humidity ratio when you know the dry-bulb and wet-bulb temperatures and the
/// pressure. Use it when you have a wet-bulb thermometer.
///
/// # Usage
///
/// Use for kg water/kg dry air from `t_dry_bulb` and `t_wet_bulb` in degC and positive
/// `pressure` in Pa. Wet bulb is -100..=200 degC and must not exceed dry bulb;
/// pressure must exceed saturation pressure at wet bulb. Dry bulb has no stated range
/// (tested -100..=200 degC); the equation denominator must be positive.
/// Use [`calc_from_t_wet_bulb`] for a complete state. Do not substitute dew point;
/// results below 1e-7 kg/kg are floored.
/// Computed in f64 and rounded once; use the f64 sibling for tighter accuracy than the
/// specification’s two-ULP f32 allowance on fixture rows.
///
/// # Errors
///
/// * [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite) for any NaN or infinite input.
/// * `OutOfRange` for wet bulb outside -100..=200 degC, nonpositive pressure,
///   or `t_dry_bulb` making the wet-bulb equation denominator nonpositive.
/// * `InconsistentInputs` for wet bulb above dry bulb or saturation pressure at wet
///   bulb at least total pressure.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si32::hum_ratio_from_t_wet_bulb;
///
/// let hum_ratio = hum_ratio_from_t_wet_bulb(-60.0, -65.0, 60000.0)?;
/// let expected = 1e-07_f32;
/// let ulp = f32::from_bits(expected.abs().to_bits() + 1) - expected.abs();
/// assert!((hum_ratio - expected).abs() <= 2.0 * ulp);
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
/// * [`t_wet_bulb_from_hum_ratio`]: inverse conversion.
/// * [`hum_ratio_from_t_dew_point`]: uses dew point instead.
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
    si::hum_ratio_from_t_wet_bulb(
        f64::from(t_dry_bulb),
        f64::from(t_wet_bulb),
        f64::from(pressure),
    )
    .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::hum_ratio_from_vap_pres`].
///
/// Tells you how many kg of water the air holds for each kg of dry air, when you know the vapour
/// pressure. Use it to move from a pressure view to a mass view.
///
/// # Usage
///
/// Use for kg water/kg dry air from nonnegative `vap_pres` and positive total `pressure`,
/// both in Pa, with vapour pressure strictly below total pressure.
/// Use [`hum_ratio_from_rel_hum`] when relative humidity is known instead.
/// Do not mix Pa and kPa or confuse partial and total pressure.
/// Results below 1e-7 kg/kg are floored, including zero vapour pressure.
/// Computed in f64 and rounded once; use the f64 sibling for tighter accuracy than the
/// specification’s two-ULP f32 allowance on fixture rows.
///
/// # Errors
///
/// * [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite) for any NaN or infinite input.
/// * `OutOfRange` for negative vapour pressure or nonpositive total pressure.
/// * `InconsistentInputs` for vapour pressure at least total pressure.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si32::hum_ratio_from_vap_pres;
///
/// let hum_ratio = hum_ratio_from_vap_pres(5.0, 60000.0)?;
/// let expected = 5.1833069422451874e-05_f32;
/// let ulp = f32::from_bits(expected.abs().to_bits() + 1) - expected.abs();
/// assert!((hum_ratio - expected).abs() <= 2.0 * ulp);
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
/// * [`vap_pres_from_hum_ratio`]: inverse conversion.
/// * [`hum_ratio_from_rel_hum`]: uses relative humidity instead.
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
    si::hum_ratio_from_vap_pres(f64::from(vap_pres), f64::from(pressure))
        .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::moist_air_density`].
///
/// Tells you the mass of 1 m3 of moist air, water included. Use it to turn an air flow in volume
/// into a flow in mass.
///
/// # Usage
///
/// Use for total moist-air mass per volume in kg/m3; use [`dry_air_density`] for dry air.
/// `t_dry_bulb` is degC above absolute zero (-273.15 degC), `hum_ratio` is nonnegative
/// kg water/kg dry air, and `pressure` is positive Pa. The spec tests -100..=200 degC
/// and 1000..=1000000 Pa, not additional domain limits. Ratios below 1e-7 are floored.
/// Do not substitute specific humidity; the result includes both dry air and water mass.
/// Computed in f64 and rounded once; use the f64 sibling for tighter accuracy than the
/// specification’s two-ULP f32 allowance on fixture rows.
///
/// # Errors
///
/// * [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite) for any NaN or infinite input.
/// * `OutOfRange` for negative humidity ratio, nonpositive pressure,
///   or temperature at or below absolute zero.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si32::moist_air_density;
///
/// let moist_air_density = moist_air_density(-60.0, 1e-05, 60000.0)?;
/// let expected = 0.9806585658687756_f32;
/// let ulp = f32::from_bits(expected.abs().to_bits() + 1) - expected.abs();
/// assert!((moist_air_density - expected).abs() <= 2.0 * ulp);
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
/// * [`dry_air_density`]: omits water vapour.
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
    si::moist_air_density(
        f64::from(t_dry_bulb),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::moist_air_enthalpy`].
///
/// Tells you the heat content of moist air, for each kg of dry air in it. Use it to size heating,
/// cooling and drying.
///
/// # Usage
///
/// Use for moist-air enthalpy in J/kg dry air; use [`dry_air_enthalpy`] for dry air.
/// `t_dry_bulb` is finite degC (no stated range; tested -100..=200 degC), and
/// `hum_ratio` is nonnegative kg water/kg dry air. Ratios below 1e-7 are floored.
/// Do not pass specific humidity or interpret the result as kJ/kg. Negative enthalpy is valid.
/// Computed in f64 and rounded once; use the f64 sibling for tighter accuracy than the
/// specification’s two-ULP f32 allowance on fixture rows.
///
/// # Errors
///
/// * [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite) for any NaN or infinite input.
/// * `OutOfRange` for negative humidity ratio.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si32::moist_air_enthalpy;
///
/// let moist_air_enthalpy = moist_air_enthalpy(-60.0, 1e-05)?;
/// let expected = -60336.106_f32;
/// let ulp = f32::from_bits(expected.abs().to_bits() + 1) - expected.abs();
/// assert!((moist_air_enthalpy - expected).abs() <= 2.0 * ulp);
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
/// * [`hum_ratio_from_enthalpy_and_t_dry_bulb`]: solves for humidity ratio.
/// * [`t_dry_bulb_from_enthalpy_and_hum_ratio`]: solves for temperature.
/// * [`dry_air_enthalpy`]: omits water vapour.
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
    si::moist_air_enthalpy(f64::from(t_dry_bulb), f64::from(hum_ratio))
        .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::moist_air_volume`].
///
/// Tells you how much space moist air takes, for each kg of dry air in it. Use it to size fans
/// and ducts.
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Usage
///
/// Use for the volume of moist air per kg of dry air; for mass per volume use
/// [`moist_air_density`]. Inputs: `t_dry_bulb` (degC, tested -100 to 200),
/// `hum_ratio` (kg/kg, 0 or more; raised to at least 1e-7) and `pressure`
/// (Pa, tested 1000 to 1000000). Result: m3 per kg of dry air.
/// Do not give the pressure in kPa. These tested ranges are not enforced.
/// Use [`si::moist_air_volume`] when you need the f64 accuracy: this result is rounded to f32.
///
/// # Errors
///
/// - [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite): an input is NaN or infinite.
/// - [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange): `hum_ratio` is below 0, `pressure` is 0 or below, or
///   `t_dry_bulb` is -273.15 degC or below.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{si, si32::moist_air_volume};
/// let wide = si::moist_air_volume(25.0, f64::from(0.01_f32), 101_325.0).unwrap();
/// assert_eq!(moist_air_volume(25.0, 0.01, 101_325.0).unwrap(), wide as f32);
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
/// - [`moist_air_density`]: mass per volume of the same state.
/// - [`dry_air_volume`]: the same volume without water vapour.
/// - [`t_dry_bulb_from_moist_air_volume_and_hum_ratio`]: the inverse.
/// - [`si::moist_air_volume`]: the f64 form.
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
    si::moist_air_volume(
        f64::from(t_dry_bulb),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::rel_hum_from_hum_ratio`].
///
/// Tells you the relative humidity when you know how much water the air holds by mass. Use it to
/// show a humidity that people know.
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Usage
///
/// Use when you know the humidity ratio; with a vapour pressure use
/// [`rel_hum_from_vap_pres`]. Inputs: `t_dry_bulb` (degC, -100 to 200),
/// `hum_ratio` (kg/kg, 0 or more; raised to at least 1e-7) and `pressure`
/// (Pa, tested 1000 to 1000000). Result: a fraction, not percent.
/// It is not clamped: a supersaturated input gives a value above 1.
/// Use [`si::rel_hum_from_hum_ratio`] when you need the f64 accuracy: this result is rounded to f32.
///
/// # Errors
///
/// - [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite): an input is NaN or infinite.
/// - [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange): `hum_ratio` is below 0, `pressure` is 0 or below, or
///   `t_dry_bulb` is outside -100 to 200 degC.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{si, si32::rel_hum_from_hum_ratio};
/// let wide = si::rel_hum_from_hum_ratio(25.0, f64::from(0.01_f32), 101_325.0).unwrap();
/// assert_eq!(rel_hum_from_hum_ratio(25.0, 0.01, 101_325.0).unwrap(), wide as f32);
/// ```
///
/// # How it fits
///
/// It is the reverse of [`hum_ratio_from_rel_hum`]. It uses [`vap_pres_from_hum_ratio`] and
/// [`sat_vap_pres`]. The function [`vapor_pressure_deficit`] builds on it.
///
/// # See also
///
/// - [`hum_ratio_from_rel_hum`]: the inverse.
/// - [`rel_hum_from_vap_pres`]: the same quantity from a vapour pressure.
/// - [`rel_hum_from_t_wet_bulb`]: the same quantity from a wet bulb.
/// - [`si::rel_hum_from_hum_ratio`]: the f64 form.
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
    si::rel_hum_from_hum_ratio(
        f64::from(t_dry_bulb),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::rel_hum_from_t_dew_point`].
///
/// Tells you the relative humidity when you know the air temperature and the dew point. Use it to
/// turn a dew-point reading into a humidity that people know.
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Usage
///
/// Use when you know the dew point; no pressure is needed. With a wet bulb use
/// [`rel_hum_from_t_wet_bulb`]. Inputs: `t_dry_bulb` and `t_dew_point`
/// (degC, each -100 to 200). Result: a fraction from 0 to 1, not percent.
/// Do not swap the two temperatures.
/// Use [`si::rel_hum_from_t_dew_point`] when you need the f64 accuracy: this result is rounded to f32.
///
/// # Errors
///
/// - [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite): an input is NaN or infinite.
/// - [`ErrorKind::InconsistentInputs`](crate::ErrorKind::InconsistentInputs): `t_dew_point` is above `t_dry_bulb`.
/// - [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange): `t_dry_bulb` or `t_dew_point` is outside
///   -100 to 200 degC.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{si, si32::rel_hum_from_t_dew_point};
/// let wide = si::rel_hum_from_t_dew_point(25.0, 14.0).unwrap();
/// assert_eq!(rel_hum_from_t_dew_point(25.0, 14.0).unwrap(), wide as f32);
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
/// - [`t_dew_point_from_rel_hum`]: the inverse.
/// - [`rel_hum_from_t_wet_bulb`]: the same quantity from a wet bulb.
/// - [`rel_hum_from_vap_pres`]: the same quantity from a vapour pressure.
/// - [`si::rel_hum_from_t_dew_point`]: the f64 form.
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
    si::rel_hum_from_t_dew_point(f64::from(t_dry_bulb), f64::from(t_dew_point))
        .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::rel_hum_from_t_wet_bulb`].
///
/// Tells you the relative humidity when you know the dry-bulb and wet-bulb temperatures and the
/// pressure. Use it with a wet-bulb thermometer.
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Usage
///
/// Use for psychrometer readings; with a dew point use
/// [`rel_hum_from_t_dew_point`]. Inputs: `t_dry_bulb` and `t_wet_bulb`
/// (degC, each -100 to 200) and `pressure` (Pa, tested 1000 to 1000000).
/// Result: a fraction, not percent. Do not swap the two temperatures.
/// Use [`si::rel_hum_from_t_wet_bulb`] when you need the f64 accuracy: this result is rounded to f32.
///
/// # Errors
///
/// - [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite): an input is NaN or infinite.
/// - [`ErrorKind::InconsistentInputs`](crate::ErrorKind::InconsistentInputs): `t_wet_bulb` is above `t_dry_bulb`, or
///   the saturation pressure at the wet bulb is not below `pressure` (names `pressure`).
/// - [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange): `pressure` is 0 or below, or a temperature is outside
///   -100 to 200 degC.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{si, si32::rel_hum_from_t_wet_bulb};
/// let wide = si::rel_hum_from_t_wet_bulb(25.0, 18.0, 101_325.0).unwrap();
/// assert_eq!(rel_hum_from_t_wet_bulb(25.0, 18.0, 101_325.0).unwrap(), wide as f32);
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
/// - [`t_wet_bulb_from_rel_hum`]: the inverse.
/// - [`rel_hum_from_t_dew_point`]: the same quantity from a dew point.
/// - [`hum_ratio_from_t_wet_bulb`]: gives the humidity ratio instead.
/// - [`si::rel_hum_from_t_wet_bulb`]: the f64 form.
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
    si::rel_hum_from_t_wet_bulb(
        f64::from(t_dry_bulb),
        f64::from(t_wet_bulb),
        f64::from(pressure),
    )
    .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::rel_hum_from_vap_pres`].
///
/// Tells you how full of water the air is, as a fraction, when you know the vapour pressure. Use
/// it to show a humidity that people know.
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Usage
///
/// Use when you know the vapour pressure; with a humidity ratio use
/// [`rel_hum_from_hum_ratio`]. Inputs: `t_dry_bulb` (degC, -100 to 200) and
/// `vap_pres` (Pa, 0 or more). Result: a fraction, not percent.
/// It is not clamped: above saturation it is more than 1. Do not give kPa.
/// Use [`si::rel_hum_from_vap_pres`] when you need the f64 accuracy: this result is rounded to f32.
///
/// # Errors
///
/// - [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite): an input is NaN or infinite.
/// - [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange): `vap_pres` is below 0, or
///   `t_dry_bulb` is outside -100 to 200 degC.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{si, si32::rel_hum_from_vap_pres};
/// let wide = si::rel_hum_from_vap_pres(25.0, 1500.0).unwrap();
/// assert_eq!(rel_hum_from_vap_pres(25.0, 1500.0).unwrap(), wide as f32);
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
/// - [`vap_pres_from_rel_hum`]: the inverse.
/// - [`rel_hum_from_hum_ratio`]: the same quantity from a humidity ratio.
/// - [`sat_vap_pres`]: the denominator of the ratio.
/// - [`si::rel_hum_from_vap_pres`]: the f64 form.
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
    si::rel_hum_from_vap_pres(f64::from(t_dry_bulb), f64::from(vap_pres))
        .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::sat_air_enthalpy`].
///
/// Tells you the heat content of air that is full of water, at a given temperature and pressure.
/// Use it for cooling-coil and drying work.
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Usage
///
/// Use for the enthalpy of saturated air; for any other moisture content use
/// [`moist_air_enthalpy`]. Inputs: `t_dry_bulb` (degC, -100 to 200) and
/// `pressure` (Pa, tested 1000 to 1000000). Result: J per kg of dry air,
/// not kJ. Hot air at low pressure has no saturated state.
/// Use [`si::sat_air_enthalpy`] when you need the f64 accuracy: this result is rounded to f32.
///
/// # Errors
///
/// - [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite): an input is NaN or infinite.
/// - [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange): `pressure` is 0 or below, or
///   `t_dry_bulb` is outside -100 to 200 degC.
/// - [`ErrorKind::InconsistentInputs`](crate::ErrorKind::InconsistentInputs): the saturation pressure at `t_dry_bulb` is not below `pressure` (names `pressure`).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{si, si32::sat_air_enthalpy};
/// let wide = si::sat_air_enthalpy(25.0, 101_325.0).unwrap();
/// assert_eq!(sat_air_enthalpy(25.0, 101_325.0).unwrap(), wide as f32);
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
/// - [`moist_air_enthalpy`]: any humidity ratio.
/// - [`sat_hum_ratio`]: the humidity ratio of the same saturated state.
/// - [`dry_air_enthalpy`]: no water vapour.
/// - [`si::sat_air_enthalpy`]: the f64 form.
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
    si::sat_air_enthalpy(f64::from(t_dry_bulb), f64::from(pressure))
        .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::sat_hum_ratio`].
///
/// Tells you the most water that air can carry, in kg per kg of dry air, at a given temperature
/// and pressure. Use it to know when air is full.
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Usage
///
/// Use for the humidity ratio of saturated air; below saturation use
/// [`hum_ratio_from_rel_hum`]. Inputs: `t_dry_bulb` (degC, -100 to 200) and
/// `pressure` (Pa, tested 1000 to 1000000). Result: kg/kg of dry air, at
/// least 1e-7. Hot air at low pressure has no saturated state.
/// Use [`si::sat_hum_ratio`] when you need the f64 accuracy: this result is rounded to f32.
///
/// # Errors
///
/// - [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite): an input is NaN or infinite.
/// - [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange): `pressure` is 0 or below, or
///   `t_dry_bulb` is outside -100 to 200 degC.
/// - [`ErrorKind::InconsistentInputs`](crate::ErrorKind::InconsistentInputs): the saturation pressure at `t_dry_bulb` is not below `pressure` (names `pressure`).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{si, si32::sat_hum_ratio};
/// let wide = si::sat_hum_ratio(25.0, 101_325.0).unwrap();
/// assert_eq!(sat_hum_ratio(25.0, 101_325.0).unwrap(), wide as f32);
/// ```
///
/// # How it fits
///
/// It chains [`sat_vap_pres`] and [`hum_ratio_from_vap_pres`]. [`degree_of_saturation`] divides a
/// humidity ratio by it. [`sat_air_enthalpy`] uses it.
///
/// # See also
///
/// - [`sat_vap_pres`]: the saturation pressure, not a ratio.
/// - [`hum_ratio_from_rel_hum`]: any relative humidity.
/// - [`degree_of_saturation`]: compares a humidity ratio with this one.
/// - [`si::sat_hum_ratio`]: the f64 form.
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
    si::sat_hum_ratio(f64::from(t_dry_bulb), f64::from(pressure))
        .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::sat_vap_pres`].
///
/// Tells you the most water vapour that air can hold at a given temperature, written as a
/// pressure. Use it as the base of most humidity work.
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Usage
///
/// Use for the saturation pressure of water vapour (over ice below 0.01 degC);
/// for unsaturated air use [`vap_pres_from_rel_hum`]. Input: `t_dry_bulb`
/// (degC, -100 to 200, not kelvin). Result: Pa, not kPa.
/// Use [`si::sat_vap_pres`] when you need the f64 accuracy: this result is rounded to f32.
///
/// # Errors
///
/// - [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite): `t_dry_bulb` is NaN or infinite.
/// - [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange): `t_dry_bulb` is outside -100 to 200 degC.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{si, si32::sat_vap_pres};
/// let wide = si::sat_vap_pres(25.0).unwrap();
/// assert_eq!(sat_vap_pres(25.0).unwrap(), wide as f32);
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
/// - [`vap_pres_from_rel_hum`]: scales this by a relative humidity.
/// - [`vap_pres_from_t_dew_point`]: the same curve at the dew point.
/// - [`sat_hum_ratio`]: saturation as a humidity ratio.
/// - [`si::sat_vap_pres`]: the f64 form.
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
    si::sat_vap_pres(f64::from(t_dry_bulb)).map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::sea_level_pressure`].
///
/// Tells you what the pressure would be at sea level, when you know the pressure at your height.
/// Use it to compare readings from places at different heights.
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Usage
///
/// Use to reduce a station reading to sea level; for the reverse use
/// [`station_pressure`]. Inputs: `station_pressure` (Pa, tested 30000 to
/// 110000), `altitude` (m, tested -500 to 10000) and `t_dry_bulb` (degC,
/// tested -100 to 200). Pressures are not checked. Do not give hPa or feet.
/// Use [`si::sea_level_pressure`] when you need the f64 accuracy: this result is rounded to f32.
///
/// # Errors
///
/// - [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite): an input is NaN or infinite.
/// - [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange): names `t_dry_bulb` when the mean air column
///   temperature is -273.15 degC or below; names `altitude` when the f64
///   result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{si, si32::sea_level_pressure};
/// let wide = si::sea_level_pressure(95_000.0, 500.0, 15.0).unwrap();
/// assert_eq!(sea_level_pressure(95_000.0, 500.0, 15.0).unwrap(), wide as f32);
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
/// - [`station_pressure`]: the inverse.
/// - [`standard_atm_pressure`]: pressure from altitude alone, with no reading.
/// - [`si::sea_level_pressure`]: the f64 form.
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
    si::sea_level_pressure(
        f64::from(station_pressure),
        f64::from(altitude),
        f64::from(t_dry_bulb),
    )
    .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::specific_hum_from_hum_ratio`].
///
/// Changes a humidity ratio into a specific humidity. The first counts water per kg of dry air.
/// The second counts water per kg of moist air.
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Usage
///
/// Use to get water mass per mass of moist air from mass per mass of dry air;
/// for the reverse use [`hum_ratio_from_specific_hum`]. Input: `hum_ratio`
/// (kg/kg, 0 or more; raised to at least 1e-7). Result: kg/kg.
/// Do not give g/kg.
/// Use [`si::specific_hum_from_hum_ratio`] when you need the f64 accuracy: this result is rounded to f32.
///
/// # Errors
///
/// - [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite): `hum_ratio` is NaN or infinite.
/// - [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange): `hum_ratio` is below 0.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{si, si32::specific_hum_from_hum_ratio};
/// let wide = si::specific_hum_from_hum_ratio(f64::from(0.01_f32)).unwrap();
/// assert_eq!(specific_hum_from_hum_ratio(0.01).unwrap(), wide as f32);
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
/// - [`hum_ratio_from_specific_hum`]: the inverse.
/// - [`si::specific_hum_from_hum_ratio`]: the f64 form.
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
    si::specific_hum_from_hum_ratio(f64::from(hum_ratio)).map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::standard_atm_pressure`].
///
/// Tells you the air pressure of a standard atmosphere at a height above sea level. Use it when
/// you have no barometer reading.
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Usage
///
/// Use to estimate pressure when you have no reading; to move a reading between
/// levels use [`station_pressure`] or [`sea_level_pressure`]. Input:
/// `altitude` (m, tested -500 to 10000; not enforced). Result: Pa.
/// Do not give feet.
/// Use [`si::standard_atm_pressure`] when you need the f64 accuracy: this result is rounded to f32.
///
/// # Errors
///
/// - [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite): `altitude` is NaN or infinite.
/// - [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange): `altitude` is so high that the base of the
///   power law is below 0.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{si, si32::standard_atm_pressure};
/// let wide = si::standard_atm_pressure(1500.0).unwrap();
/// assert_eq!(standard_atm_pressure(1500.0).unwrap(), wide as f32);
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
/// - [`standard_atm_temperature`]: the temperature of the same atmosphere.
/// - [`station_pressure`]: starts from a sea level reading.
/// - [`si::standard_atm_pressure`]: the f64 form.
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
    si::standard_atm_pressure(f64::from(altitude)).map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::standard_atm_temperature`].
///
/// Tells you the air temperature of a standard atmosphere at a height above sea level. Use it as
/// a default when you have no measured temperature.
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Usage
///
/// Use for the temperature of the standard atmosphere, not of the weather; for
/// its pressure use [`standard_atm_pressure`]. Input: `altitude` (m, tested
/// -500 to 10000; not enforced). Result: degC. Do not give feet.
/// Use [`si::standard_atm_temperature`] when you need the f64 accuracy: this result is rounded to f32.
///
/// # Errors
///
/// - [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite): `altitude` is NaN or infinite.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{si, si32::standard_atm_temperature};
/// let wide = si::standard_atm_temperature(1500.0).unwrap();
/// assert_eq!(standard_atm_temperature(1500.0).unwrap(), wide as f32);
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
/// - [`standard_atm_pressure`]: the pressure of the same atmosphere.
/// - [`si::standard_atm_temperature`]: the f64 form.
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
    si::standard_atm_temperature(f64::from(altitude)).map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::station_pressure`].
///
/// Tells you the pressure that a barometer shows at your height, when you know the sea-level
/// pressure of a weather report. It is the reverse of `sea_level_pressure`.
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Usage
///
/// Use to get the pressure at a station from a sea level value; for the reverse
/// use [`sea_level_pressure`]. Inputs: `sea_level_pressure` (Pa, tested 30000
/// to 110000), `altitude` (m, tested -500 to 10000) and `t_dry_bulb` (degC,
/// tested -100 to 200). Pressures are not checked. Do not give hPa or feet.
/// Use [`si::station_pressure`] when you need the f64 accuracy: this result is rounded to f32.
///
/// # Errors
///
/// - [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite): an input is NaN or infinite.
/// - [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange): names `t_dry_bulb` when the mean air column
///   temperature is -273.15 degC or below; names `altitude` when the f64
///   result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{si, si32::station_pressure};
/// let wide = si::station_pressure(101_325.0, 500.0, 15.0).unwrap();
/// assert_eq!(station_pressure(101_325.0, 500.0, 15.0).unwrap(), wide as f32);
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
/// - [`sea_level_pressure`]: the inverse.
/// - [`standard_atm_pressure`]: pressure from altitude alone, with no reading.
/// - [`si::station_pressure`]: the f64 form.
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
    si::station_pressure(
        f64::from(sea_level_pressure),
        f64::from(altitude),
        f64::from(t_dry_bulb),
    )
    .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::t_celsius_from_t_kelvin`].
///
/// Changes a temperature from kelvin to degrees Celsius. Use it to show an absolute temperature
/// in a common scale.
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Usage
///
/// Use to convert kelvin to the degC that this module takes; for the reverse
/// use [`t_kelvin_from_t_celsius`]. Input: `t_kelvin` (K, tested 173.15 to
/// 473.15). No range is checked, so a value below 0 K is accepted.
/// Use [`si::t_celsius_from_t_kelvin`] when you need the f64 accuracy: this result is rounded to f32.
///
/// # Errors
///
/// - [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite): `t_kelvin` is NaN or infinite.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{si, si32::t_celsius_from_t_kelvin};
/// let wide = si::t_celsius_from_t_kelvin(f64::from(298.15_f32)).unwrap();
/// assert_eq!(t_celsius_from_t_kelvin(298.15).unwrap(), wide as f32);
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
/// - [`t_kelvin_from_t_celsius`]: the inverse.
/// - [`si::t_celsius_from_t_kelvin`]: the f64 form.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#t_celsius_from_t_kelvin`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetTCelsiusFromTKelvin and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn t_celsius_from_t_kelvin(t_kelvin: f32) -> Result<f32, Error> {
    si::t_celsius_from_t_kelvin(f64::from(t_kelvin)).map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::t_dew_point_from_hum_ratio`].
///
/// Tells you the dew point when you know how much water the air holds by mass. Use it when your
/// data is a humidity ratio.
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Usage
///
/// Use when you know the humidity ratio; with a relative humidity use
/// [`t_dew_point_from_rel_hum`]. Inputs: `t_dry_bulb` (degC, -100 to 200),
/// `hum_ratio` (kg/kg, 0 or more; raised to at least 1e-7) and `pressure`
/// (Pa, tested 1000 to 1000000). Result: degC, never above `t_dry_bulb`.
/// Use [`si::t_dew_point_from_hum_ratio`] when you need the f64 accuracy: this result is rounded to f32.
///
/// # Errors
///
/// - [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite): an input is NaN or infinite.
/// - [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange): `hum_ratio` is below 0, `pressure` is 0 or below,
///   `t_dry_bulb` is outside -100 to 200 degC, or the vapour pressure
///   is outside the saturation curve (names `hum_ratio`).
/// - [`ErrorKind::NoConvergence`](crate::ErrorKind::NoConvergence): the solver
///   does not converge (names `hum_ratio`).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{si, si32::t_dew_point_from_hum_ratio};
/// let wide = si::t_dew_point_from_hum_ratio(25.0, f64::from(0.01_f32), 101_325.0).unwrap();
/// assert_eq!(t_dew_point_from_hum_ratio(25.0, 0.01, 101_325.0).unwrap(), wide as f32);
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
/// - [`hum_ratio_from_t_dew_point`]: the inverse.
/// - [`t_dew_point_from_rel_hum`]: the same quantity from a relative humidity.
/// - [`t_dew_point_from_vap_pres`]: the same quantity from a vapour pressure.
/// - [`si::t_dew_point_from_hum_ratio`]: the f64 form.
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
    si::t_dew_point_from_hum_ratio(
        f64::from(t_dry_bulb),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::t_dew_point_from_rel_hum`].
///
/// Tells you the temperature at which the air starts to drop water, when you know the temperature
/// and the relative humidity. Use it to check if a wall or a pipe will get wet.
///
/// # Usage
///
/// Find the dew point in degC from `t_dry_bulb` in -100..=200 degC and
/// `rel_hum` in 0..=1 (a fraction, not a percentage). Use
/// [`t_dew_point_from_hum_ratio`] when the water mass ratio is known instead.
/// Zero or very low humidity has no dew point in the supported temperature range.
/// Use [`si::t_dew_point_from_rel_hum`] to retain f64 precision; f32 results round once.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] for NaN or infinite inputs.
/// * [`crate::ErrorKind::OutOfRange`] for a dry bulb or humidity outside the ranges
///   above, or a humidity giving vapour pressure outside the saturation-pressure
///   range at -100..=200 degC (including zero humidity).
/// * [`crate::ErrorKind::NoConvergence`] if the dew-point solver reaches its iteration limit.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si32::t_dew_point_from_rel_hum;
///
/// let t_dew_point = t_dew_point_from_rel_hum(-60.0, 0.05)?;
/// let expected = -80.0781937_f32;
/// // The specification allows two units in the last place for f32.
/// assert!(t_dew_point.to_bits().abs_diff(expected.to_bits()) <= 2);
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
/// * [`t_dew_point_from_hum_ratio`]: uses a water mass ratio.
/// * [`rel_hum_from_t_dew_point`]: recovers relative humidity.
/// * [`si::t_dew_point_from_rel_hum`]: retains f64 precision.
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
    si::t_dew_point_from_rel_hum(f64::from(t_dry_bulb), f64::from(rel_hum))
        .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::t_dew_point_from_t_wet_bulb`].
///
/// Tells you the dew point when you know the dry-bulb and wet-bulb temperatures and the pressure.
/// Use it when you have a wet-bulb thermometer.
///
/// # Usage
///
/// Find the dew point in degC from dry- and wet-bulb temperatures, both in
/// -100..=200 degC, and total `pressure` > 0 Pa. Use [`t_dew_point_from_rel_hum`]
/// when relative humidity is known instead. The wet bulb must not exceed the dry
/// bulb; total pressure must exceed saturation pressure at the wet bulb.
/// Use [`si::t_dew_point_from_t_wet_bulb`] to retain f64 precision; f32 results round once.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] for NaN or infinite inputs.
/// * [`crate::ErrorKind::OutOfRange`] for temperatures outside -100..=200 degC,
///   pressure <= 0, or a derived vapour pressure outside the saturation-pressure
///   range at -100..=200 degC; the last error names `t_wet_bulb`.
/// * [`crate::ErrorKind::InconsistentInputs`] for a wet bulb above the dry bulb,
///   or saturation pressure at the wet bulb >= total pressure.
/// * [`crate::ErrorKind::NoConvergence`] if the dew-point solver reaches its iteration limit.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si32::t_dew_point_from_t_wet_bulb;
///
/// let t_dew_point = t_dew_point_from_t_wet_bulb(-60.0, -65.0, 60000.0)?;
/// let expected = -90.0207443_f32;
/// // The specification allows two units in the last place for f32.
/// assert!(t_dew_point.to_bits().abs_diff(expected.to_bits()) <= 2);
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
/// * [`t_wet_bulb_from_t_dew_point`]: finds the wet bulb instead.
/// * [`si::t_dew_point_from_t_wet_bulb`]: retains f64 precision.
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
    si::t_dew_point_from_t_wet_bulb(
        f64::from(t_dry_bulb),
        f64::from(t_wet_bulb),
        f64::from(pressure),
    )
    .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::t_dew_point_from_vap_pres`].
///
/// Tells you the dew point when you know the vapour pressure. Use it when your data is a pressure
/// of water vapour.
///
/// # Usage
///
/// Find the dew point in degC from `t_dry_bulb` in -100..=200 degC and `vap_pres`
/// in Pa, between the f64 saturation pressures at -100 and 200 degC, inclusive.
/// Use [`t_dew_point_from_rel_hum`] when relative humidity is known instead.
/// The result is capped at the dry bulb. Zero vapour pressure is invalid;
/// rounding an endpoint pressure to f32 can put it outside the accepted interval.
/// Use [`si::t_dew_point_from_vap_pres`] to retain f64 precision; f32 results round once.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] for NaN or infinite inputs.
/// * [`crate::ErrorKind::OutOfRange`] for a dry bulb outside -100..=200 degC or
///   vapour pressure outside the endpoint saturation pressures, including zero.
/// * [`crate::ErrorKind::NoConvergence`] if the dew-point solver reaches its iteration limit.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si32::t_dew_point_from_vap_pres;
///
/// let t_dew_point = t_dew_point_from_vap_pres(-60.0, 5.0)?;
/// let expected = -60.0_f32;
/// // The specification allows two units in the last place for f32.
/// assert!(t_dew_point.to_bits().abs_diff(expected.to_bits()) <= 2);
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
/// * [`vap_pres_from_t_dew_point`]: converts dew point to vapour pressure.
/// * [`t_dew_point_from_rel_hum`]: uses relative humidity.
/// * [`si::t_dew_point_from_vap_pres`]: retains f64 precision.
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
    si::t_dew_point_from_vap_pres(f64::from(t_dry_bulb), f64::from(vap_pres))
        .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::t_dry_bulb_from_enthalpy_and_hum_ratio`].
///
/// Tells you the air temperature when you know the heat content and the humidity ratio. Use it to
/// undo a moist-air enthalpy calculation.
///
/// # Usage
///
/// Recover dry-bulb temperature in degC from `enthalpy` in J/kg of dry air and
/// `hum_ratio` >= 0 in kg water/kg dry air. Enthalpy has no stated range; the spec
/// tests -60000..=2400000 J/kg. Use [`moist_air_enthalpy`] for the forward calculation.
/// Do not supply kJ/kg. Humidity ratios below 1e-7 are raised to 1e-7.
/// Use [`si::t_dry_bulb_from_enthalpy_and_hum_ratio`] to retain f64 precision; f32 results round once.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] for NaN or infinite inputs.
/// * [`crate::ErrorKind::OutOfRange`] for a negative humidity ratio.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si32::t_dry_bulb_from_enthalpy_and_hum_ratio;
///
/// let t_dry_bulb = t_dry_bulb_from_enthalpy_and_hum_ratio(-20000.0, 1e-05)?;
/// let expected = -19.9052086_f32;
/// // The specification allows two units in the last place for f32.
/// assert!(t_dry_bulb.to_bits().abs_diff(expected.to_bits()) <= 2);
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
/// * [`moist_air_enthalpy`]: calculates enthalpy from temperature.
/// * [`t_dry_bulb_from_moist_air_volume_and_hum_ratio`]: uses specific volume instead.
/// * [`si::t_dry_bulb_from_enthalpy_and_hum_ratio`]: retains f64 precision.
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
    si::t_dry_bulb_from_enthalpy_and_hum_ratio(f64::from(enthalpy), f64::from(hum_ratio))
        .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::t_dry_bulb_from_moist_air_volume_and_hum_ratio`].
///
/// Tells you the air temperature when you know the volume of the air and the humidity ratio. Use
/// it to undo a moist-air volume calculation.
///
/// # Usage
///
/// Recover dry-bulb temperature in degC from `volume` in m3/kg dry air,
/// `hum_ratio` >= 0 in kg water/kg dry air and total `pressure` > 0 Pa.
/// Volume has no stated range; the spec tests 0.5..=1.5 m3/kg.
/// Use [`moist_air_volume`] for the forward calculation. Volume is per mass of dry
/// air, not moist air; humidity ratios below 1e-7 are raised to 1e-7.
/// A finite f64 result can round to f32 infinity without an error.
/// Use [`si::t_dry_bulb_from_moist_air_volume_and_hum_ratio`] to retain f64 precision; f32 results round once.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] for NaN or infinite inputs.
/// * [`crate::ErrorKind::OutOfRange`] for a negative humidity ratio or pressure <= 0.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si32::t_dry_bulb_from_moist_air_volume_and_hum_ratio;
///
/// let t_dry_bulb = t_dry_bulb_from_moist_air_volume_and_hum_ratio(0.8, 1e-05, 60000.0)?;
/// let expected = -105.929771_f32;
/// // The specification allows two units in the last place for f32.
/// assert!(t_dry_bulb.to_bits().abs_diff(expected.to_bits()) <= 2);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # How it fits
///
/// It is the reverse of [`moist_air_volume`] for the temperature.
///
/// # See also
///
/// * [`moist_air_volume`]: calculates volume from temperature.
/// * [`t_dry_bulb_from_enthalpy_and_hum_ratio`]: uses enthalpy instead.
/// * [`si::t_dry_bulb_from_moist_air_volume_and_hum_ratio`]: retains f64 precision.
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
    si::t_dry_bulb_from_moist_air_volume_and_hum_ratio(
        f64::from(volume),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::t_kelvin_from_t_celsius`].
///
/// Changes a temperature from degrees Celsius to kelvin. Use it when a formula needs absolute
/// temperature.
///
/// # Usage
///
/// Convert `t_celsius` from degC to kelvin; use [`t_celsius_from_t_kelvin`] for the
/// reverse conversion. Any finite input is accepted, including temperatures below
/// absolute zero; the spec tests -100..=200 degC. Do not pass kelvin as the input.
/// Use [`si::t_kelvin_from_t_celsius`] to retain f64 precision; f32 results round once.
///
/// # Errors
///
/// Returns [`crate::ErrorKind::NonFinite`] for a NaN or infinite input.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si32::t_kelvin_from_t_celsius;
///
/// let t_kelvin = t_kelvin_from_t_celsius(-40.0)?;
/// let expected = 233.149994_f32;
/// // The specification allows two units in the last place for f32.
/// assert!(t_kelvin.to_bits().abs_diff(expected.to_bits()) <= 2);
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
/// * [`t_celsius_from_t_kelvin`]: converts kelvin back to Celsius.
/// * [`si::t_kelvin_from_t_celsius`]: retains f64 precision.
///
/// # References
///
/// * Method: `docs/methods/si-ip.md#t_kelvin_from_t_celsius`.
/// * The PsychroLib Contributors (2023), PsychroLib 2.5.0, src/python/psychrolib/__init__.py
///   (MIT licence); src/python/psychrolib/__init__.py at commit
///   3066345dc8cf91bf59134147cf917f982c1fce13, function GetTKelvinFromTCelsius and its
///   docstring; read directly.
/// * ASHRAE (2017), ASHRAE Handbook - Fundamentals, chapter 1 (2017); missing; not read.
pub fn t_kelvin_from_t_celsius(t_celsius: f32) -> Result<f32, Error> {
    si::t_kelvin_from_t_celsius(f64::from(t_celsius)).map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::t_wet_bulb_from_hum_ratio`].
///
/// Tells you what a wet-bulb thermometer would show, when you know how much water the air holds
/// by mass. Use it when your data is a humidity ratio.
///
/// # Usage
///
/// Find wet-bulb temperature in degC from `t_dry_bulb` in -100..=200 degC,
/// `hum_ratio` >= 0 in kg water/kg dry air and total `pressure` > 0 Pa.
/// Use [`t_wet_bulb_from_rel_hum`] when relative humidity is known instead.
/// Humidity ratios below 1e-7 are raised to 1e-7; very dry states can still give
/// a vapour pressure below the supported dew-point range.
/// Use [`si::t_wet_bulb_from_hum_ratio`] to retain f64 precision; f32 results round once.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] for NaN or infinite inputs.
/// * [`crate::ErrorKind::OutOfRange`] for a dry bulb outside -100..=200 degC,
///   negative humidity ratio, pressure <= 0, or a humidity ratio giving vapour
///   pressure outside the saturation-pressure range at -100..=200 degC.
/// * [`crate::ErrorKind::NoConvergence`] if the dew-point or wet-bulb solver reaches
///   its iteration limit.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si32::t_wet_bulb_from_hum_ratio;
///
/// let t_wet_bulb = t_wet_bulb_from_hum_ratio(-60.0, 1e-05, 60000.0)?;
/// let expected = -60.0034142_f32;
/// // The specification allows two units in the last place for f32.
/// assert!(t_wet_bulb.to_bits().abs_diff(expected.to_bits()) <= 2);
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
/// * [`hum_ratio_from_t_wet_bulb`]: recovers the water mass ratio.
/// * [`t_wet_bulb_from_rel_hum`]: uses relative humidity.
/// * [`si::t_wet_bulb_from_hum_ratio`]: retains f64 precision.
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
    si::t_wet_bulb_from_hum_ratio(
        f64::from(t_dry_bulb),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::t_wet_bulb_from_rel_hum`].
///
/// Tells you what a wet-bulb thermometer would show, when you know the temperature, the relative
/// humidity and the pressure. Use it for cooling and heat-stress work.
///
/// # Usage
///
/// Find wet-bulb temperature in degC from `t_dry_bulb` in -100..=200 degC,
/// `rel_hum` in 0..=1 and total `pressure` > 0 Pa. Use
/// [`t_wet_bulb_from_hum_ratio`] when the water mass ratio is known instead.
/// Relative humidity is a fraction, not a percentage; even zero humidity can fail
/// if the floored humidity ratio gives a dew point below the supported range.
/// Use [`si::t_wet_bulb_from_rel_hum`] to retain f64 precision; f32 results round once.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] for NaN or infinite inputs.
/// * [`crate::ErrorKind::OutOfRange`] for a dry bulb or humidity outside the ranges
///   above, pressure <= 0, or a derived vapour pressure outside the supported
///   dew-point range; the last error names `rel_hum`.
/// * [`crate::ErrorKind::InconsistentInputs`] if the initial vapour pressure >= total pressure.
/// * [`crate::ErrorKind::NoConvergence`] if either temperature solver reaches its iteration limit.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si32::t_wet_bulb_from_rel_hum;
///
/// let t_wet_bulb = t_wet_bulb_from_rel_hum(-60.0, 0.05, 60000.0)?;
/// let expected = -60.0299911_f32;
/// // The specification allows two units in the last place for f32.
/// assert!(t_wet_bulb.to_bits().abs_diff(expected.to_bits()) <= 2);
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
/// * [`t_wet_bulb_from_hum_ratio`]: uses a water mass ratio.
/// * [`rel_hum_from_t_wet_bulb`]: recovers relative humidity.
/// * [`si::t_wet_bulb_from_rel_hum`]: retains f64 precision.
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
    si::t_wet_bulb_from_rel_hum(
        f64::from(t_dry_bulb),
        f64::from(rel_hum),
        f64::from(pressure),
    )
    .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::t_wet_bulb_from_t_dew_point`].
///
/// Tells you what a wet-bulb thermometer would show, when you know the dew point. Use it when a
/// dew-point sensor is your source.
///
/// # Usage
///
/// Find wet-bulb temperature in degC from dry-bulb and dew-point temperatures,
/// both in -100..=200 degC, and total `pressure` > 0 Pa.
/// Use [`t_wet_bulb_from_rel_hum`] when relative humidity is known instead.
/// The dew point must not exceed the dry bulb; total pressure must exceed the
/// saturation pressure at the dew point. Temperatures are Celsius, not kelvin.
/// Use [`si::t_wet_bulb_from_t_dew_point`] to retain f64 precision; f32 results round once.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] for NaN or infinite inputs.
/// * [`crate::ErrorKind::OutOfRange`] for temperatures outside -100..=200 degC,
///   pressure <= 0, or a derived vapour pressure outside the supported dew-point
///   range (after humidity-ratio flooring); the last error names `t_dew_point`.
/// * [`crate::ErrorKind::InconsistentInputs`] for a dew point above the dry bulb,
///   or saturation pressure at the dew point >= total pressure.
/// * [`crate::ErrorKind::NoConvergence`] if either temperature solver reaches its iteration limit.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si32::t_wet_bulb_from_t_dew_point;
///
/// let t_wet_bulb = t_wet_bulb_from_t_dew_point(-60.0, -70.0, 60000.0)?;
/// let expected = -60.0239258_f32;
/// // The specification allows two units in the last place for f32.
/// assert!(t_wet_bulb.to_bits().abs_diff(expected.to_bits()) <= 2);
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
/// * [`t_dew_point_from_t_wet_bulb`]: finds the dew point instead.
/// * [`t_wet_bulb_from_rel_hum`]: uses relative humidity.
/// * [`si::t_wet_bulb_from_t_dew_point`]: retains f64 precision.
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
    si::t_wet_bulb_from_t_dew_point(
        f64::from(t_dry_bulb),
        f64::from(t_dew_point),
        f64::from(pressure),
    )
    .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::vap_pres_from_hum_ratio`].
///
/// Tells you the vapour pressure of the air when you know the humidity ratio and the air
/// pressure. Use it to move from a mass view to a pressure view of the water.
///
/// # Usage
///
/// Find water-vapour partial pressure in Pa from `hum_ratio` >= 0 in kg water/kg
/// dry air and total `pressure` > 0 Pa. Use [`vap_pres_from_rel_hum`] when relative
/// humidity is known instead. Do not pass specific humidity (kg water/kg moist air).
/// Humidity ratios below 1e-7 are raised to 1e-7, so zero does not give zero pressure.
/// Use [`si::vap_pres_from_hum_ratio`] to retain f64 precision; f32 results round once.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] for NaN or infinite inputs.
/// * [`crate::ErrorKind::OutOfRange`] for a negative humidity ratio or pressure <= 0.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si32::vap_pres_from_hum_ratio;
///
/// let vap_pres = vap_pres_from_hum_ratio(1e-05, 60000.0)?;
/// let expected = 0.964700043_f32;
/// // The specification allows two units in the last place for f32.
/// assert!(vap_pres.to_bits().abs_diff(expected.to_bits()) <= 2);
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
/// * [`hum_ratio_from_vap_pres`]: recovers the water mass ratio.
/// * [`vap_pres_from_rel_hum`]: uses relative humidity.
/// * [`si::vap_pres_from_hum_ratio`]: retains f64 precision.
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
    si::vap_pres_from_hum_ratio(f64::from(hum_ratio), f64::from(pressure))
        .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::vap_pres_from_rel_hum`].
///
/// Tells you how much water vapour the air holds, as a pressure, when you know the temperature
/// and the relative humidity. Use it when a sensor gives relative humidity.
///
/// # Usage
///
/// Find water-vapour partial pressure in Pa from `t_dry_bulb` in -100..=200 degC
/// and `rel_hum` in 0..=1. Use [`vap_pres_from_hum_ratio`] when the water mass ratio
/// is known instead. Relative humidity is a fraction, not a percentage; zero gives
/// zero pressure here, although that pressure has no supported dew point.
/// Use [`si::vap_pres_from_rel_hum`] to retain f64 precision; f32 results round once.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] for NaN or infinite inputs.
/// * [`crate::ErrorKind::OutOfRange`] for a dry bulb outside -100..=200 degC or
///   relative humidity outside 0..=1.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si32::vap_pres_from_rel_hum;
///
/// let vap_pres = vap_pres_from_rel_hum(-60.0, 0.05)?;
/// let expected = 0.0540836565_f32;
/// // The specification allows two units in the last place for f32.
/// assert!(vap_pres.to_bits().abs_diff(expected.to_bits()) <= 2);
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
/// * [`rel_hum_from_vap_pres`]: recovers relative humidity.
/// * [`vap_pres_from_hum_ratio`]: uses a water mass ratio.
/// * [`si::vap_pres_from_rel_hum`]: retains f64 precision.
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
    si::vap_pres_from_rel_hum(f64::from(t_dry_bulb), f64::from(rel_hum))
        .map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::vap_pres_from_t_dew_point`].
///
/// Tells you how much water vapour the air holds when you know its dew point. Use it when a
/// dew-point sensor is your source.
///
/// # Usage
///
/// Find water-vapour partial pressure in Pa from `t_dew_point` in -100..=200 degC.
/// Use [`vap_pres_from_rel_hum`] when dry bulb and relative humidity are known
/// instead. Supply dew point, not dry bulb, unless the air is saturated;
/// temperatures are Celsius, not kelvin.
/// Use [`si::vap_pres_from_t_dew_point`] to retain f64 precision; f32 results round once.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] for a NaN or infinite dew point.
/// * [`crate::ErrorKind::OutOfRange`] for a dew point outside -100..=200 degC.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::si32::vap_pres_from_t_dew_point;
///
/// let vap_pres = vap_pres_from_t_dew_point(-70.0)?;
/// let expected = 0.261795014_f32;
/// // The specification allows two units in the last place for f32.
/// assert!(vap_pres.to_bits().abs_diff(expected.to_bits()) <= 2);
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
/// * [`t_dew_point_from_vap_pres`]: finds dew point from vapour pressure.
/// * [`vap_pres_from_rel_hum`]: uses relative humidity.
/// * [`sat_vap_pres`]: uses the saturation temperature.
/// * [`si::vap_pres_from_t_dew_point`]: retains f64 precision.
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
    si::vap_pres_from_t_dew_point(f64::from(t_dew_point)).map(crate::single_precision::round_to_f32)
}

/// Single-precision version of [`si::vapor_pressure_deficit`].
///
/// Tells you how much more water vapour the air could still take. Use it for plants, drying and
/// other work where dryness of the air matters.
///
/// # Usage
///
/// Find saturation pressure minus actual vapour pressure in Pa from `t_dry_bulb`
/// in -100..=200 degC, `hum_ratio` >= 0 in kg water/kg dry air and total
/// `pressure` > 0 Pa. Use [`vap_pres_from_hum_ratio`] for actual vapour pressure instead.
/// Humidity ratios below 1e-7 are raised to 1e-7. Supersaturation gives a negative
/// deficit; it is not rejected or clamped to zero. Use f64 for small deficits near saturation.
/// Use [`si::vapor_pressure_deficit`] to retain f64 precision; f32 results round once.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] for NaN or infinite inputs.
/// * [`crate::ErrorKind::OutOfRange`] for a dry bulb outside -100..=200 degC,
///   a negative humidity ratio or pressure <= 0.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{si, si32::vapor_pressure_deficit};
///
/// let hum_ratio = 1e-05_f32;
/// let deficit = vapor_pressure_deficit(-60.0, hum_ratio, 60000.0)?;
/// // Compare the same inputs: rounding humidity can affect a small deficit.
/// let expected = si::vapor_pressure_deficit(-60.0, f64::from(hum_ratio), 60000.0)?;
/// assert_eq!(deficit, expected as f32);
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
/// * [`vap_pres_from_hum_ratio`]: returns actual vapour pressure.
/// * [`sat_vap_pres`]: returns saturation pressure.
/// * [`degree_of_saturation`]: returns a humidity-ratio fraction.
/// * [`si::vapor_pressure_deficit`]: retains f64 precision.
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
    si::vapor_pressure_deficit(
        f64::from(t_dry_bulb),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(crate::single_precision::round_to_f32)
}

// ---- numbers with an uncertainty (the `_u` and `_propagate` forms) ------------------------------
crate::uncertain::define_u_functions!(f32, crate::system::SI, "si32");
crate::uncertain::scalar_u!(
    f32,
    crate::system::SI,
    "si32",
    t_celsius_from_t_kelvin,
    t_celsius_from_t_kelvin_u,
    t_celsius_from_t_kelvin_propagate,
    [t_kelvin]
);
crate::uncertain::scalar_u!(
    f32,
    crate::system::SI,
    "si32",
    t_kelvin_from_t_celsius,
    t_kelvin_from_t_celsius_u,
    t_kelvin_from_t_celsius_propagate,
    [t_celsius]
);
