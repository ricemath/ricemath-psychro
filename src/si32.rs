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
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::calc_from_rel_hum`] on the widened inputs.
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
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::calc_from_t_dew_point`] on the widened inputs.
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
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::calc_from_t_wet_bulb`] on the widened inputs.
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
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::degree_of_saturation`] on the widened inputs.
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
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::dry_air_density`] on the widened inputs.
pub fn dry_air_density(t_dry_bulb: f32, pressure: f32) -> Result<f32, Error> {
    si::dry_air_density(f64::from(t_dry_bulb), f64::from(pressure)).map(|value| value as f32)
}

/// Single-precision version of [`si::dry_air_enthalpy`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::dry_air_enthalpy`] on the widened inputs.
pub fn dry_air_enthalpy(t_dry_bulb: f32) -> Result<f32, Error> {
    si::dry_air_enthalpy(f64::from(t_dry_bulb)).map(|value| value as f32)
}

/// Single-precision version of [`si::dry_air_volume`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::dry_air_volume`] on the widened inputs.
pub fn dry_air_volume(t_dry_bulb: f32, pressure: f32) -> Result<f32, Error> {
    si::dry_air_volume(f64::from(t_dry_bulb), f64::from(pressure)).map(|value| value as f32)
}

/// Single-precision version of [`si::hum_ratio_from_enthalpy_and_t_dry_bulb`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::hum_ratio_from_enthalpy_and_t_dry_bulb`] on the widened inputs.
pub fn hum_ratio_from_enthalpy_and_t_dry_bulb(
    enthalpy: f32,
    t_dry_bulb: f32,
) -> Result<f32, Error> {
    si::hum_ratio_from_enthalpy_and_t_dry_bulb(f64::from(enthalpy), f64::from(t_dry_bulb))
        .map(|value| value as f32)
}

/// Single-precision version of [`si::hum_ratio_from_rel_hum`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::hum_ratio_from_rel_hum`] on the widened inputs.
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
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::hum_ratio_from_specific_hum`] on the widened inputs.
pub fn hum_ratio_from_specific_hum(specific_hum: f32) -> Result<f32, Error> {
    si::hum_ratio_from_specific_hum(f64::from(specific_hum)).map(|value| value as f32)
}

/// Single-precision version of [`si::hum_ratio_from_t_dew_point`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::hum_ratio_from_t_dew_point`] on the widened inputs.
pub fn hum_ratio_from_t_dew_point(t_dew_point: f32, pressure: f32) -> Result<f32, Error> {
    si::hum_ratio_from_t_dew_point(f64::from(t_dew_point), f64::from(pressure))
        .map(|value| value as f32)
}

/// Single-precision version of [`si::hum_ratio_from_t_wet_bulb`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::hum_ratio_from_t_wet_bulb`] on the widened inputs.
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
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::hum_ratio_from_vap_pres`] on the widened inputs.
pub fn hum_ratio_from_vap_pres(vap_pres: f32, pressure: f32) -> Result<f32, Error> {
    si::hum_ratio_from_vap_pres(f64::from(vap_pres), f64::from(pressure)).map(|value| value as f32)
}

/// Single-precision version of [`si::moist_air_density`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::moist_air_density`] on the widened inputs.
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
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::moist_air_enthalpy`] on the widened inputs.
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
/// # See also
///
/// * [`t_dew_point_from_hum_ratio`]: uses a water mass ratio.
/// * [`rel_hum_from_t_dew_point`]: recovers relative humidity.
/// * [`si::t_dew_point_from_rel_hum`]: retains f64 precision.
pub fn t_dew_point_from_rel_hum(t_dry_bulb: f32, rel_hum: f32) -> Result<f32, Error> {
    si::t_dew_point_from_rel_hum(f64::from(t_dry_bulb), f64::from(rel_hum))
        .map(|value| value as f32)
}

/// Single-precision version of [`si::t_dew_point_from_t_wet_bulb`].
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
/// # See also
///
/// * [`t_dew_point_from_rel_hum`]: uses relative humidity.
/// * [`t_wet_bulb_from_t_dew_point`]: finds the wet bulb instead.
/// * [`si::t_dew_point_from_t_wet_bulb`]: retains f64 precision.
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
/// # See also
///
/// * [`vap_pres_from_t_dew_point`]: converts dew point to vapour pressure.
/// * [`t_dew_point_from_rel_hum`]: uses relative humidity.
/// * [`si::t_dew_point_from_vap_pres`]: retains f64 precision.
pub fn t_dew_point_from_vap_pres(t_dry_bulb: f32, vap_pres: f32) -> Result<f32, Error> {
    si::t_dew_point_from_vap_pres(f64::from(t_dry_bulb), f64::from(vap_pres))
        .map(|value| value as f32)
}

/// Single-precision version of [`si::t_dry_bulb_from_enthalpy_and_hum_ratio`].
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
/// # See also
///
/// * [`moist_air_enthalpy`]: calculates enthalpy from temperature.
/// * [`t_dry_bulb_from_moist_air_volume_and_hum_ratio`]: uses specific volume instead.
/// * [`si::t_dry_bulb_from_enthalpy_and_hum_ratio`]: retains f64 precision.
pub fn t_dry_bulb_from_enthalpy_and_hum_ratio(enthalpy: f32, hum_ratio: f32) -> Result<f32, Error> {
    si::t_dry_bulb_from_enthalpy_and_hum_ratio(f64::from(enthalpy), f64::from(hum_ratio))
        .map(|value| value as f32)
}

/// Single-precision version of [`si::t_dry_bulb_from_moist_air_volume_and_hum_ratio`].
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
/// # See also
///
/// * [`moist_air_volume`]: calculates volume from temperature.
/// * [`t_dry_bulb_from_enthalpy_and_hum_ratio`]: uses enthalpy instead.
/// * [`si::t_dry_bulb_from_moist_air_volume_and_hum_ratio`]: retains f64 precision.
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
/// # See also
///
/// * [`t_celsius_from_t_kelvin`]: converts kelvin back to Celsius.
/// * [`si::t_kelvin_from_t_celsius`]: retains f64 precision.
pub fn t_kelvin_from_t_celsius(t_celsius: f32) -> Result<f32, Error> {
    si::t_kelvin_from_t_celsius(f64::from(t_celsius)).map(|value| value as f32)
}

/// Single-precision version of [`si::t_wet_bulb_from_hum_ratio`].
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
/// # See also
///
/// * [`hum_ratio_from_t_wet_bulb`]: recovers the water mass ratio.
/// * [`t_wet_bulb_from_rel_hum`]: uses relative humidity.
/// * [`si::t_wet_bulb_from_hum_ratio`]: retains f64 precision.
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
/// # See also
///
/// * [`t_wet_bulb_from_hum_ratio`]: uses a water mass ratio.
/// * [`rel_hum_from_t_wet_bulb`]: recovers relative humidity.
/// * [`si::t_wet_bulb_from_rel_hum`]: retains f64 precision.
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
/// # See also
///
/// * [`t_dew_point_from_t_wet_bulb`]: finds the dew point instead.
/// * [`t_wet_bulb_from_rel_hum`]: uses relative humidity.
/// * [`si::t_wet_bulb_from_t_dew_point`]: retains f64 precision.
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
/// # See also
///
/// * [`hum_ratio_from_vap_pres`]: recovers the water mass ratio.
/// * [`vap_pres_from_rel_hum`]: uses relative humidity.
/// * [`si::vap_pres_from_hum_ratio`]: retains f64 precision.
pub fn vap_pres_from_hum_ratio(hum_ratio: f32, pressure: f32) -> Result<f32, Error> {
    si::vap_pres_from_hum_ratio(f64::from(hum_ratio), f64::from(pressure)).map(|value| value as f32)
}

/// Single-precision version of [`si::vap_pres_from_rel_hum`].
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
/// # See also
///
/// * [`rel_hum_from_vap_pres`]: recovers relative humidity.
/// * [`vap_pres_from_hum_ratio`]: uses a water mass ratio.
/// * [`si::vap_pres_from_rel_hum`]: retains f64 precision.
pub fn vap_pres_from_rel_hum(t_dry_bulb: f32, rel_hum: f32) -> Result<f32, Error> {
    si::vap_pres_from_rel_hum(f64::from(t_dry_bulb), f64::from(rel_hum)).map(|value| value as f32)
}

/// Single-precision version of [`si::vap_pres_from_t_dew_point`].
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
/// # See also
///
/// * [`t_dew_point_from_vap_pres`]: finds dew point from vapour pressure.
/// * [`vap_pres_from_rel_hum`]: uses relative humidity.
/// * [`sat_vap_pres`]: uses the saturation temperature.
/// * [`si::vap_pres_from_t_dew_point`]: retains f64 precision.
pub fn vap_pres_from_t_dew_point(t_dew_point: f32) -> Result<f32, Error> {
    si::vap_pres_from_t_dew_point(f64::from(t_dew_point)).map(|value| value as f32)
}

/// Single-precision version of [`si::vapor_pressure_deficit`].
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
/// # See also
///
/// * [`vap_pres_from_hum_ratio`]: returns actual vapour pressure.
/// * [`sat_vap_pres`]: returns saturation pressure.
/// * [`degree_of_saturation`]: returns a humidity-ratio fraction.
/// * [`si::vapor_pressure_deficit`]: retains f64 precision.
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
