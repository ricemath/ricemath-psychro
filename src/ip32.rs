//! Single-precision IP API, with the units and domains of [`crate::ip`].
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
use crate::{Error, MoistAir32, ip};

/// Single-precision version of [`ip::calc_from_rel_hum`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::calc_from_rel_hum`] on the widened inputs.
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
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::calc_from_t_dew_point`] on the widened inputs.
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
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::calc_from_t_wet_bulb`] on the widened inputs.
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
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::degree_of_saturation`] on the widened inputs.
pub fn degree_of_saturation(t_dry_bulb: f32, hum_ratio: f32, pressure: f32) -> Result<f32, Error> {
    ip::degree_of_saturation(
        f64::from(t_dry_bulb),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`ip::dry_air_density`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::dry_air_density`] on the widened inputs.
pub fn dry_air_density(t_dry_bulb: f32, pressure: f32) -> Result<f32, Error> {
    ip::dry_air_density(f64::from(t_dry_bulb), f64::from(pressure)).map(|value| value as f32)
}

/// Single-precision version of [`ip::dry_air_enthalpy`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::dry_air_enthalpy`] on the widened inputs.
pub fn dry_air_enthalpy(t_dry_bulb: f32) -> Result<f32, Error> {
    ip::dry_air_enthalpy(f64::from(t_dry_bulb)).map(|value| value as f32)
}

/// Single-precision version of [`ip::dry_air_volume`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::dry_air_volume`] on the widened inputs.
pub fn dry_air_volume(t_dry_bulb: f32, pressure: f32) -> Result<f32, Error> {
    ip::dry_air_volume(f64::from(t_dry_bulb), f64::from(pressure)).map(|value| value as f32)
}

/// Single-precision version of [`ip::hum_ratio_from_enthalpy_and_t_dry_bulb`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::hum_ratio_from_enthalpy_and_t_dry_bulb`] on the widened inputs.
pub fn hum_ratio_from_enthalpy_and_t_dry_bulb(
    enthalpy: f32,
    t_dry_bulb: f32,
) -> Result<f32, Error> {
    ip::hum_ratio_from_enthalpy_and_t_dry_bulb(f64::from(enthalpy), f64::from(t_dry_bulb))
        .map(|value| value as f32)
}

/// Single-precision version of [`ip::hum_ratio_from_rel_hum`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::hum_ratio_from_rel_hum`] on the widened inputs.
pub fn hum_ratio_from_rel_hum(t_dry_bulb: f32, rel_hum: f32, pressure: f32) -> Result<f32, Error> {
    ip::hum_ratio_from_rel_hum(
        f64::from(t_dry_bulb),
        f64::from(rel_hum),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`ip::hum_ratio_from_specific_hum`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::hum_ratio_from_specific_hum`] on the widened inputs.
pub fn hum_ratio_from_specific_hum(specific_hum: f32) -> Result<f32, Error> {
    ip::hum_ratio_from_specific_hum(f64::from(specific_hum)).map(|value| value as f32)
}

/// Single-precision version of [`ip::hum_ratio_from_t_dew_point`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::hum_ratio_from_t_dew_point`] on the widened inputs.
pub fn hum_ratio_from_t_dew_point(t_dew_point: f32, pressure: f32) -> Result<f32, Error> {
    ip::hum_ratio_from_t_dew_point(f64::from(t_dew_point), f64::from(pressure))
        .map(|value| value as f32)
}

/// Single-precision version of [`ip::hum_ratio_from_t_wet_bulb`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::hum_ratio_from_t_wet_bulb`] on the widened inputs.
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
    .map(|value| value as f32)
}

/// Single-precision version of [`ip::hum_ratio_from_vap_pres`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::hum_ratio_from_vap_pres`] on the widened inputs.
pub fn hum_ratio_from_vap_pres(vap_pres: f32, pressure: f32) -> Result<f32, Error> {
    ip::hum_ratio_from_vap_pres(f64::from(vap_pres), f64::from(pressure)).map(|value| value as f32)
}

/// Single-precision version of [`ip::moist_air_density`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::moist_air_density`] on the widened inputs.
pub fn moist_air_density(t_dry_bulb: f32, hum_ratio: f32, pressure: f32) -> Result<f32, Error> {
    ip::moist_air_density(
        f64::from(t_dry_bulb),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`ip::moist_air_enthalpy`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::moist_air_enthalpy`] on the widened inputs.
pub fn moist_air_enthalpy(t_dry_bulb: f32, hum_ratio: f32) -> Result<f32, Error> {
    ip::moist_air_enthalpy(f64::from(t_dry_bulb), f64::from(hum_ratio)).map(|value| value as f32)
}

/// Single-precision version of [`ip::moist_air_volume`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::moist_air_volume`] on the widened inputs.
pub fn moist_air_volume(t_dry_bulb: f32, hum_ratio: f32, pressure: f32) -> Result<f32, Error> {
    ip::moist_air_volume(
        f64::from(t_dry_bulb),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`ip::rel_hum_from_hum_ratio`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::rel_hum_from_hum_ratio`] on the widened inputs.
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
    .map(|value| value as f32)
}

/// Single-precision version of [`ip::rel_hum_from_t_dew_point`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::rel_hum_from_t_dew_point`] on the widened inputs.
pub fn rel_hum_from_t_dew_point(t_dry_bulb: f32, t_dew_point: f32) -> Result<f32, Error> {
    ip::rel_hum_from_t_dew_point(f64::from(t_dry_bulb), f64::from(t_dew_point))
        .map(|value| value as f32)
}

/// Single-precision version of [`ip::rel_hum_from_t_wet_bulb`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::rel_hum_from_t_wet_bulb`] on the widened inputs.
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
    .map(|value| value as f32)
}

/// Single-precision version of [`ip::rel_hum_from_vap_pres`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::rel_hum_from_vap_pres`] on the widened inputs.
pub fn rel_hum_from_vap_pres(t_dry_bulb: f32, vap_pres: f32) -> Result<f32, Error> {
    ip::rel_hum_from_vap_pres(f64::from(t_dry_bulb), f64::from(vap_pres)).map(|value| value as f32)
}

/// Single-precision version of [`ip::sat_air_enthalpy`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::sat_air_enthalpy`] on the widened inputs.
pub fn sat_air_enthalpy(t_dry_bulb: f32, pressure: f32) -> Result<f32, Error> {
    ip::sat_air_enthalpy(f64::from(t_dry_bulb), f64::from(pressure)).map(|value| value as f32)
}

/// Single-precision version of [`ip::sat_hum_ratio`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::sat_hum_ratio`] on the widened inputs.
pub fn sat_hum_ratio(t_dry_bulb: f32, pressure: f32) -> Result<f32, Error> {
    ip::sat_hum_ratio(f64::from(t_dry_bulb), f64::from(pressure)).map(|value| value as f32)
}

/// Single-precision version of [`ip::sat_vap_pres`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::sat_vap_pres`] on the widened inputs.
pub fn sat_vap_pres(t_dry_bulb: f32) -> Result<f32, Error> {
    ip::sat_vap_pres(f64::from(t_dry_bulb)).map(|value| value as f32)
}

/// Single-precision version of [`ip::sea_level_pressure`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::sea_level_pressure`] on the widened inputs.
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
    .map(|value| value as f32)
}

/// Single-precision version of [`ip::specific_hum_from_hum_ratio`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::specific_hum_from_hum_ratio`] on the widened inputs.
pub fn specific_hum_from_hum_ratio(hum_ratio: f32) -> Result<f32, Error> {
    ip::specific_hum_from_hum_ratio(f64::from(hum_ratio)).map(|value| value as f32)
}

/// Single-precision version of [`ip::standard_atm_pressure`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::standard_atm_pressure`] on the widened inputs.
pub fn standard_atm_pressure(altitude: f32) -> Result<f32, Error> {
    ip::standard_atm_pressure(f64::from(altitude)).map(|value| value as f32)
}

/// Single-precision version of [`ip::standard_atm_temperature`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::standard_atm_temperature`] on the widened inputs.
pub fn standard_atm_temperature(altitude: f32) -> Result<f32, Error> {
    ip::standard_atm_temperature(f64::from(altitude)).map(|value| value as f32)
}

/// Single-precision version of [`ip::station_pressure`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::station_pressure`] on the widened inputs.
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
    .map(|value| value as f32)
}

/// Single-precision version of [`ip::t_dew_point_from_hum_ratio`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::t_dew_point_from_hum_ratio`] on the widened inputs.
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
    .map(|value| value as f32)
}

/// Single-precision version of [`ip::t_dew_point_from_rel_hum`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::t_dew_point_from_rel_hum`] on the widened inputs.
pub fn t_dew_point_from_rel_hum(t_dry_bulb: f32, rel_hum: f32) -> Result<f32, Error> {
    ip::t_dew_point_from_rel_hum(f64::from(t_dry_bulb), f64::from(rel_hum))
        .map(|value| value as f32)
}

/// Single-precision version of [`ip::t_dew_point_from_t_wet_bulb`].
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
/// # See also
///
/// * [`t_dew_point_from_rel_hum`]: uses relative humidity.
/// * [`t_dew_point_from_vap_pres`]: uses vapour pressure.
/// * [`ip::t_dew_point_from_t_wet_bulb`]: returns f64.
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
    .map(|value| value as f32)
}

/// Single-precision version of [`ip::t_dew_point_from_vap_pres`].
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
/// # See also
///
/// * [`vap_pres_from_t_dew_point`]: converts dew point back to pressure.
/// * [`t_dew_point_from_rel_hum`]: uses relative humidity.
/// * [`ip::t_dew_point_from_vap_pres`]: returns f64.
pub fn t_dew_point_from_vap_pres(t_dry_bulb: f32, vap_pres: f32) -> Result<f32, Error> {
    ip::t_dew_point_from_vap_pres(f64::from(t_dry_bulb), f64::from(vap_pres))
        .map(|value| value as f32)
}

/// Single-precision version of [`ip::t_dry_bulb_from_enthalpy_and_hum_ratio`].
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
/// # See also
///
/// * [`moist_air_enthalpy`]: computes enthalpy from temperature.
/// * [`hum_ratio_from_enthalpy_and_t_dry_bulb`]: solves for humidity ratio.
/// * [`ip::t_dry_bulb_from_enthalpy_and_hum_ratio`]: returns f64.
pub fn t_dry_bulb_from_enthalpy_and_hum_ratio(enthalpy: f32, hum_ratio: f32) -> Result<f32, Error> {
    ip::t_dry_bulb_from_enthalpy_and_hum_ratio(f64::from(enthalpy), f64::from(hum_ratio))
        .map(|value| value as f32)
}

/// Single-precision version of [`ip::t_dry_bulb_from_moist_air_volume_and_hum_ratio`].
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
/// # See also
///
/// * [`moist_air_volume`]: computes specific volume from temperature.
/// * [`t_dry_bulb_from_enthalpy_and_hum_ratio`]: uses enthalpy.
/// * [`ip::t_dry_bulb_from_moist_air_volume_and_hum_ratio`]: returns f64.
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
    .map(|value| value as f32)
}

/// Single-precision version of [`ip::t_fahrenheit_from_t_rankine`].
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
/// # See also
///
/// * [`t_rankine_from_t_fahrenheit`]: converts Fahrenheit to Rankine.
/// * [`ip::t_fahrenheit_from_t_rankine`]: returns f64.
pub fn t_fahrenheit_from_t_rankine(t_rankine: f32) -> Result<f32, Error> {
    ip::t_fahrenheit_from_t_rankine(f64::from(t_rankine)).map(|value| value as f32)
}

/// Single-precision version of [`ip::t_rankine_from_t_fahrenheit`].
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
/// # See also
///
/// * [`t_fahrenheit_from_t_rankine`]: converts Rankine to Fahrenheit.
/// * [`ip::t_rankine_from_t_fahrenheit`]: returns f64.
pub fn t_rankine_from_t_fahrenheit(t_fahrenheit: f32) -> Result<f32, Error> {
    ip::t_rankine_from_t_fahrenheit(f64::from(t_fahrenheit)).map(|value| value as f32)
}

/// Single-precision version of [`ip::t_wet_bulb_from_hum_ratio`].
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
/// # See also
///
/// * [`t_wet_bulb_from_rel_hum`]: uses relative humidity.
/// * [`hum_ratio_from_t_wet_bulb`]: converts wet bulb back to humidity ratio.
/// * [`ip::t_wet_bulb_from_hum_ratio`]: returns f64.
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
    .map(|value| value as f32)
}

/// Single-precision version of [`ip::t_wet_bulb_from_rel_hum`].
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
/// # See also
///
/// * [`t_wet_bulb_from_hum_ratio`]: uses humidity ratio.
/// * [`rel_hum_from_t_wet_bulb`]: converts wet bulb back to relative humidity.
/// * [`ip::t_wet_bulb_from_rel_hum`]: returns f64.
pub fn t_wet_bulb_from_rel_hum(t_dry_bulb: f32, rel_hum: f32, pressure: f32) -> Result<f32, Error> {
    ip::t_wet_bulb_from_rel_hum(
        f64::from(t_dry_bulb),
        f64::from(rel_hum),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`ip::t_wet_bulb_from_t_dew_point`].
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
/// # See also
///
/// * [`t_dew_point_from_t_wet_bulb`]: converts wet bulb back to dew point.
/// * [`t_wet_bulb_from_hum_ratio`]: uses humidity ratio.
/// * [`ip::t_wet_bulb_from_t_dew_point`]: returns f64.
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
    .map(|value| value as f32)
}

/// Single-precision version of [`ip::vap_pres_from_hum_ratio`].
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
/// # See also
///
/// * [`hum_ratio_from_vap_pres`]: converts pressure back to humidity ratio.
/// * [`vap_pres_from_t_dew_point`]: uses dew point.
/// * [`ip::vap_pres_from_hum_ratio`]: returns f64.
pub fn vap_pres_from_hum_ratio(hum_ratio: f32, pressure: f32) -> Result<f32, Error> {
    ip::vap_pres_from_hum_ratio(f64::from(hum_ratio), f64::from(pressure)).map(|value| value as f32)
}

/// Single-precision version of [`ip::vap_pres_from_rel_hum`].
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
/// # See also
///
/// * [`rel_hum_from_vap_pres`]: converts pressure back to relative humidity.
/// * [`vap_pres_from_hum_ratio`]: uses humidity ratio and total pressure.
/// * [`ip::vap_pres_from_rel_hum`]: returns f64.
pub fn vap_pres_from_rel_hum(t_dry_bulb: f32, rel_hum: f32) -> Result<f32, Error> {
    ip::vap_pres_from_rel_hum(f64::from(t_dry_bulb), f64::from(rel_hum)).map(|value| value as f32)
}

/// Single-precision version of [`ip::vap_pres_from_t_dew_point`].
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
/// # See also
///
/// * [`t_dew_point_from_vap_pres`]: converts pressure back to dew point.
/// * [`sat_vap_pres`]: evaluates saturation pressure at a temperature.
/// * [`ip::vap_pres_from_t_dew_point`]: returns f64.
pub fn vap_pres_from_t_dew_point(t_dew_point: f32) -> Result<f32, Error> {
    ip::vap_pres_from_t_dew_point(f64::from(t_dew_point)).map(|value| value as f32)
}

/// Single-precision version of [`ip::vapor_pressure_deficit`].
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
/// # See also
///
/// * [`vap_pres_from_hum_ratio`]: returns actual partial pressure.
/// * [`sat_vap_pres`]: returns saturation pressure.
/// * [`ip::vapor_pressure_deficit`]: returns f64.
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
    .map(|value| value as f32)
}
