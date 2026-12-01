//! Single-precision SI API, with the units and domains of [`crate::si`].
//!
//! Inputs are widened to `f64`; the complete calculation uses the f64 API.
//! Each successful scalar or state field is rounded to `f32` once at the end,
//! unless its specification states a precision exception. Errors are unchanged.
//! A finite f64 result outside the f32 range rounds to infinity; tiny results
//! may round to a subnormal or signed zero. The f64 accuracy bounds apply
//! before this final rounding, not to the returned f32 value.

#![expect(
    clippy::cast_possible_truncation,
    reason = "lint standard v1 baseline: refactory clears it"
)]
use crate::{Error, MoistAir32, si};

/// Single-precision version of [`si::calc_from_rel_hum`].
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
/// # See also
///
/// * [`calc_from_t_dew_point`]: state from a measured dew point.
/// * [`calc_from_t_wet_bulb`]: state from a measured wet bulb.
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
/// # See also
///
/// * [`calc_from_rel_hum`]: state from relative humidity.
/// * [`calc_from_t_wet_bulb`]: state from wet bulb.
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
/// # See also
///
/// * [`calc_from_rel_hum`]: state from relative humidity.
/// * [`calc_from_t_dew_point`]: state from dew point.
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
/// # See also
///
/// * [`sat_hum_ratio`]: saturated humidity ratio.
/// * [`rel_hum_from_hum_ratio`]: vapour-pressure ratio instead of mass-ratio fraction.
pub fn degree_of_saturation(t_dry_bulb: f32, hum_ratio: f32, pressure: f32) -> Result<f32, Error> {
    si::degree_of_saturation(
        f64::from(t_dry_bulb),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`si::dry_air_density`].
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
/// # See also
///
/// * [`dry_air_volume`]: reciprocal specific volume.
/// * [`moist_air_density`]: includes water mass.
pub fn dry_air_density(t_dry_bulb: f32, pressure: f32) -> Result<f32, Error> {
    si::dry_air_density(f64::from(t_dry_bulb), f64::from(pressure)).map(|value| value as f32)
}

/// Single-precision version of [`si::dry_air_enthalpy`].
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
/// # See also
///
/// * [`moist_air_enthalpy`]: includes water vapour.
/// * [`si::dry_air_enthalpy`]: f64 result.
pub fn dry_air_enthalpy(t_dry_bulb: f32) -> Result<f32, Error> {
    si::dry_air_enthalpy(f64::from(t_dry_bulb)).map(|value| value as f32)
}

/// Single-precision version of [`si::dry_air_volume`].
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
/// # See also
///
/// * [`dry_air_density`]: reciprocal density.
/// * [`moist_air_volume`]: includes water vapour.
pub fn dry_air_volume(t_dry_bulb: f32, pressure: f32) -> Result<f32, Error> {
    si::dry_air_volume(f64::from(t_dry_bulb), f64::from(pressure)).map(|value| value as f32)
}

/// Single-precision version of [`si::hum_ratio_from_enthalpy_and_t_dry_bulb`].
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
/// # See also
///
/// * [`moist_air_enthalpy`]: forward calculation.
/// * [`t_dry_bulb_from_enthalpy_and_hum_ratio`]: solves for temperature instead.
pub fn hum_ratio_from_enthalpy_and_t_dry_bulb(
    enthalpy: f32,
    t_dry_bulb: f32,
) -> Result<f32, Error> {
    si::hum_ratio_from_enthalpy_and_t_dry_bulb(f64::from(enthalpy), f64::from(t_dry_bulb))
        .map(|value| value as f32)
}

/// Single-precision version of [`si::hum_ratio_from_rel_hum`].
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
/// # See also
///
/// * [`rel_hum_from_hum_ratio`]: inverse conversion.
/// * [`hum_ratio_from_t_dew_point`]: uses dew point instead.
pub fn hum_ratio_from_rel_hum(t_dry_bulb: f32, rel_hum: f32, pressure: f32) -> Result<f32, Error> {
    si::hum_ratio_from_rel_hum(
        f64::from(t_dry_bulb),
        f64::from(rel_hum),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`si::hum_ratio_from_specific_hum`].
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
/// # See also
///
/// * [`specific_hum_from_hum_ratio`]: inverse mass-basis conversion.
/// * [`hum_ratio_from_rel_hum`]: uses relative humidity instead.
pub fn hum_ratio_from_specific_hum(specific_hum: f32) -> Result<f32, Error> {
    si::hum_ratio_from_specific_hum(f64::from(specific_hum)).map(|value| value as f32)
}

/// Single-precision version of [`si::hum_ratio_from_t_dew_point`].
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
/// # See also
///
/// * [`t_dew_point_from_hum_ratio`]: inverse with a dry-bulb limit.
/// * [`hum_ratio_from_t_wet_bulb`]: uses wet bulb instead.
pub fn hum_ratio_from_t_dew_point(t_dew_point: f32, pressure: f32) -> Result<f32, Error> {
    si::hum_ratio_from_t_dew_point(f64::from(t_dew_point), f64::from(pressure))
        .map(|value| value as f32)
}

/// Single-precision version of [`si::hum_ratio_from_t_wet_bulb`].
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
/// # See also
///
/// * [`t_wet_bulb_from_hum_ratio`]: inverse conversion.
/// * [`hum_ratio_from_t_dew_point`]: uses dew point instead.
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
    .map(|value| value as f32)
}

/// Single-precision version of [`si::hum_ratio_from_vap_pres`].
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
/// # See also
///
/// * [`vap_pres_from_hum_ratio`]: inverse conversion.
/// * [`hum_ratio_from_rel_hum`]: uses relative humidity instead.
pub fn hum_ratio_from_vap_pres(vap_pres: f32, pressure: f32) -> Result<f32, Error> {
    si::hum_ratio_from_vap_pres(f64::from(vap_pres), f64::from(pressure)).map(|value| value as f32)
}

/// Single-precision version of [`si::moist_air_density`].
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
/// # See also
///
/// * [`moist_air_volume`]: volume per mass of dry air.
/// * [`dry_air_density`]: omits water vapour.
pub fn moist_air_density(t_dry_bulb: f32, hum_ratio: f32, pressure: f32) -> Result<f32, Error> {
    si::moist_air_density(
        f64::from(t_dry_bulb),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`si::moist_air_enthalpy`].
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
/// # See also
///
/// * [`hum_ratio_from_enthalpy_and_t_dry_bulb`]: solves for humidity ratio.
/// * [`t_dry_bulb_from_enthalpy_and_hum_ratio`]: solves for temperature.
/// * [`dry_air_enthalpy`]: omits water vapour.
pub fn moist_air_enthalpy(t_dry_bulb: f32, hum_ratio: f32) -> Result<f32, Error> {
    si::moist_air_enthalpy(f64::from(t_dry_bulb), f64::from(hum_ratio)).map(|value| value as f32)
}

/// Single-precision version of [`si::moist_air_volume`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::moist_air_volume`] on the widened inputs.
pub fn moist_air_volume(t_dry_bulb: f32, hum_ratio: f32, pressure: f32) -> Result<f32, Error> {
    si::moist_air_volume(
        f64::from(t_dry_bulb),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`si::rel_hum_from_hum_ratio`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::rel_hum_from_hum_ratio`] on the widened inputs.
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
    .map(|value| value as f32)
}

/// Single-precision version of [`si::rel_hum_from_t_dew_point`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::rel_hum_from_t_dew_point`] on the widened inputs.
pub fn rel_hum_from_t_dew_point(t_dry_bulb: f32, t_dew_point: f32) -> Result<f32, Error> {
    si::rel_hum_from_t_dew_point(f64::from(t_dry_bulb), f64::from(t_dew_point))
        .map(|value| value as f32)
}

/// Single-precision version of [`si::rel_hum_from_t_wet_bulb`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::rel_hum_from_t_wet_bulb`] on the widened inputs.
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
    .map(|value| value as f32)
}

/// Single-precision version of [`si::rel_hum_from_vap_pres`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::rel_hum_from_vap_pres`] on the widened inputs.
pub fn rel_hum_from_vap_pres(t_dry_bulb: f32, vap_pres: f32) -> Result<f32, Error> {
    si::rel_hum_from_vap_pres(f64::from(t_dry_bulb), f64::from(vap_pres)).map(|value| value as f32)
}

/// Single-precision version of [`si::sat_air_enthalpy`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::sat_air_enthalpy`] on the widened inputs.
pub fn sat_air_enthalpy(t_dry_bulb: f32, pressure: f32) -> Result<f32, Error> {
    si::sat_air_enthalpy(f64::from(t_dry_bulb), f64::from(pressure)).map(|value| value as f32)
}

/// Single-precision version of [`si::sat_hum_ratio`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::sat_hum_ratio`] on the widened inputs.
pub fn sat_hum_ratio(t_dry_bulb: f32, pressure: f32) -> Result<f32, Error> {
    si::sat_hum_ratio(f64::from(t_dry_bulb), f64::from(pressure)).map(|value| value as f32)
}

/// Single-precision version of [`si::sat_vap_pres`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::sat_vap_pres`] on the widened inputs.
pub fn sat_vap_pres(t_dry_bulb: f32) -> Result<f32, Error> {
    si::sat_vap_pres(f64::from(t_dry_bulb)).map(|value| value as f32)
}

/// Single-precision version of [`si::sea_level_pressure`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::sea_level_pressure`] on the widened inputs.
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
    .map(|value| value as f32)
}

/// Single-precision version of [`si::specific_hum_from_hum_ratio`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::specific_hum_from_hum_ratio`] on the widened inputs.
pub fn specific_hum_from_hum_ratio(hum_ratio: f32) -> Result<f32, Error> {
    si::specific_hum_from_hum_ratio(f64::from(hum_ratio)).map(|value| value as f32)
}

/// Single-precision version of [`si::standard_atm_pressure`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::standard_atm_pressure`] on the widened inputs.
pub fn standard_atm_pressure(altitude: f32) -> Result<f32, Error> {
    si::standard_atm_pressure(f64::from(altitude)).map(|value| value as f32)
}

/// Single-precision version of [`si::standard_atm_temperature`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::standard_atm_temperature`] on the widened inputs.
pub fn standard_atm_temperature(altitude: f32) -> Result<f32, Error> {
    si::standard_atm_temperature(f64::from(altitude)).map(|value| value as f32)
}

/// Single-precision version of [`si::station_pressure`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::station_pressure`] on the widened inputs.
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
    .map(|value| value as f32)
}

/// Single-precision version of [`si::t_celsius_from_t_kelvin`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::t_celsius_from_t_kelvin`] on the widened inputs.
pub fn t_celsius_from_t_kelvin(t_kelvin: f32) -> Result<f32, Error> {
    si::t_celsius_from_t_kelvin(f64::from(t_kelvin)).map(|value| value as f32)
}

/// Single-precision version of [`si::t_dew_point_from_hum_ratio`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::t_dew_point_from_hum_ratio`] on the widened inputs.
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
    .map(|value| value as f32)
}

/// Single-precision version of [`si::t_dew_point_from_rel_hum`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::t_dew_point_from_rel_hum`] on the widened inputs.
pub fn t_dew_point_from_rel_hum(t_dry_bulb: f32, rel_hum: f32) -> Result<f32, Error> {
    si::t_dew_point_from_rel_hum(f64::from(t_dry_bulb), f64::from(rel_hum))
        .map(|value| value as f32)
}

/// Single-precision version of [`si::t_dew_point_from_t_wet_bulb`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::t_dew_point_from_t_wet_bulb`] on the widened inputs.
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
    .map(|value| value as f32)
}

/// Single-precision version of [`si::t_dew_point_from_vap_pres`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::t_dew_point_from_vap_pres`] on the widened inputs.
pub fn t_dew_point_from_vap_pres(t_dry_bulb: f32, vap_pres: f32) -> Result<f32, Error> {
    si::t_dew_point_from_vap_pres(f64::from(t_dry_bulb), f64::from(vap_pres))
        .map(|value| value as f32)
}

/// Single-precision version of [`si::t_dry_bulb_from_enthalpy_and_hum_ratio`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::t_dry_bulb_from_enthalpy_and_hum_ratio`] on the widened inputs.
pub fn t_dry_bulb_from_enthalpy_and_hum_ratio(enthalpy: f32, hum_ratio: f32) -> Result<f32, Error> {
    si::t_dry_bulb_from_enthalpy_and_hum_ratio(f64::from(enthalpy), f64::from(hum_ratio))
        .map(|value| value as f32)
}

/// Single-precision version of [`si::t_dry_bulb_from_moist_air_volume_and_hum_ratio`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::t_dry_bulb_from_moist_air_volume_and_hum_ratio`] on the widened inputs.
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
    .map(|value| value as f32)
}

/// Single-precision version of [`si::t_kelvin_from_t_celsius`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::t_kelvin_from_t_celsius`] on the widened inputs.
pub fn t_kelvin_from_t_celsius(t_celsius: f32) -> Result<f32, Error> {
    si::t_kelvin_from_t_celsius(f64::from(t_celsius)).map(|value| value as f32)
}

/// Single-precision version of [`si::t_wet_bulb_from_hum_ratio`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::t_wet_bulb_from_hum_ratio`] on the widened inputs.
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
    .map(|value| value as f32)
}

/// Single-precision version of [`si::t_wet_bulb_from_rel_hum`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::t_wet_bulb_from_rel_hum`] on the widened inputs.
pub fn t_wet_bulb_from_rel_hum(t_dry_bulb: f32, rel_hum: f32, pressure: f32) -> Result<f32, Error> {
    si::t_wet_bulb_from_rel_hum(
        f64::from(t_dry_bulb),
        f64::from(rel_hum),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`si::t_wet_bulb_from_t_dew_point`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::t_wet_bulb_from_t_dew_point`] on the widened inputs.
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
    .map(|value| value as f32)
}

/// Single-precision version of [`si::vap_pres_from_hum_ratio`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::vap_pres_from_hum_ratio`] on the widened inputs.
pub fn vap_pres_from_hum_ratio(hum_ratio: f32, pressure: f32) -> Result<f32, Error> {
    si::vap_pres_from_hum_ratio(f64::from(hum_ratio), f64::from(pressure)).map(|value| value as f32)
}

/// Single-precision version of [`si::vap_pres_from_rel_hum`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::vap_pres_from_rel_hum`] on the widened inputs.
pub fn vap_pres_from_rel_hum(t_dry_bulb: f32, rel_hum: f32) -> Result<f32, Error> {
    si::vap_pres_from_rel_hum(f64::from(t_dry_bulb), f64::from(rel_hum)).map(|value| value as f32)
}

/// Single-precision version of [`si::vap_pres_from_t_dew_point`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::vap_pres_from_t_dew_point`] on the widened inputs.
pub fn vap_pres_from_t_dew_point(t_dew_point: f32) -> Result<f32, Error> {
    si::vap_pres_from_t_dew_point(f64::from(t_dew_point)).map(|value| value as f32)
}

/// Single-precision version of [`si::vapor_pressure_deficit`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::vapor_pressure_deficit`] on the widened inputs.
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
    .map(|value| value as f32)
}
